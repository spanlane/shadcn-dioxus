/// Validates that `target_path` stays safely within `project_root`.
///
/// Exact pure-Rust port of `shadcn-ui`'s `isSafeTarget` (`is-safe-target.ts:3-98`):
/// - Rejects null bytes (`\0`).
/// - Iteratively percent-decodes to catch double/multi-encoded traversal (`%252e%252e%252f`)
///   and rejects malformed percent escapes (`%zz`) or invalid UTF-8.
/// - Normalizes Windows backslashes (`\`) to `/`.
/// - Strips framework catch-all route brackets (`[...slug]`) before checking for `..`.
/// - Rejects `..`, ASCII control characters (`0x00..=0x1f`), and `~/../` combinations.
/// - Rejects Windows drive-letter paths on non-Windows targets (and outside `project_root` on Windows).
/// - Enforces root containment while allowing `""` and `"."`.
pub fn is_safe_target(target_path: &str, project_root: &str) -> bool {
    if target_path.contains('\0') {
        return false;
    }

    let Some(decoded_path) = iterative_percent_decode(target_path) else {
        return false;
    };

    if decoded_path.contains('\0') {
        return false;
    }

    let decoded_slashes = decoded_path.replace('\\', "/");
    let normalized_target = normalize_posix_path(&decoded_slashes);
    let root_slashes = project_root.replace('\\', "/");
    let normalized_root_owned = normalize_posix_path(&root_slashes);
    let normalized_root = strip_trailing_slash(&normalized_root_owned);

    if has_path_traversal(&normalized_target)
        || has_path_traversal(&decoded_path)
        || has_path_traversal(target_path)
    {
        return false;
    }

    let clean_target = strip_catchall_brackets(target_path);
    let clean_decoded = strip_catchall_brackets(&decoded_path);

    if has_suspicious_pattern(&clean_target) || has_suspicious_pattern(&clean_decoded) {
        return false;
    }

    if (target_path.contains('~') || decoded_path.contains('~'))
        && (target_path.contains("../") || decoded_path.contains("../"))
    {
        return false;
    }

    if is_windows_drive_path(&decoded_path) {
        if cfg!(windows) {
            let target_lower = decoded_slashes.to_ascii_lowercase();
            let root_lower = strip_trailing_slash(&root_slashes).to_ascii_lowercase();
            return target_lower == root_lower
                || target_lower.starts_with(&format!("{root_lower}/"));
        }
        return false;
    }

    if normalized_target.starts_with('/') {
        let target_clean = strip_trailing_slash(&normalized_target);
        if normalized_root == "/" {
            return target_clean.starts_with('/');
        }
        return target_clean == normalized_root
            || target_clean.starts_with(&format!("{normalized_root}/"));
    }

    let resolved = if normalized_target == "." || normalized_target.is_empty() {
        normalized_root.to_string()
    } else if normalized_root == "/" {
        normalize_posix_path(&format!("/{normalized_target}"))
    } else {
        normalize_posix_path(&format!("{normalized_root}/{normalized_target}"))
    };
    let resolved_clean = strip_trailing_slash(&resolved);

    if normalized_root == "/" {
        resolved_clean.starts_with('/')
    } else {
        resolved_clean == normalized_root
            || resolved_clean.starts_with(&format!("{normalized_root}/"))
    }
}

fn iterative_percent_decode(input: &str) -> Option<String> {
    const MAX_ITERATIONS: usize = 16;

    let mut current = input.to_string();
    let mut iterations = 0;

    while current.contains('%') {
        if iterations >= MAX_ITERATIONS {
            return None;
        }
        let next = percent_decode_once(&current)?;
        if next == current {
            break;
        }
        current = next;
        iterations += 1;
    }

    Some(current)
}

fn percent_decode_once(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = hex_nibble(bytes[i + 1])?;
            let lo = hex_nibble(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }

    String::from_utf8(out).ok()
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn strip_catchall_brackets(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start) = rest.find("[...") {
        out.push_str(&rest[..start]);
        let after_prefix = &rest[start + 4..];
        if let Some(end) = after_prefix.find(']') {
            rest = &after_prefix[end + 1..];
        } else {
            out.push_str(&rest[start..]);
            return out;
        }
    }

    out.push_str(rest);
    out
}

fn has_path_traversal(path: &str) -> bool {
    strip_catchall_brackets(path).contains("..")
}

fn has_suspicious_pattern(clean: &str) -> bool {
    if clean.contains("..") {
        return true;
    }
    clean.bytes().any(|b| b <= 0x1f)
}

fn is_windows_drive_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'/' || bytes[2] == b'\\')
}

fn normalize_posix_path(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }

    let is_abs = path.starts_with('/');
    let mut stack: Vec<&str> = Vec::new();

    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if let Some(&top) = stack.last() {
                    if top != ".." {
                        stack.pop();
                    } else if !is_abs {
                        stack.push("..");
                    }
                } else if !is_abs {
                    stack.push("..");
                }
            }
            seg => stack.push(seg),
        }
    }

    if is_abs {
        if stack.is_empty() {
            "/".to_string()
        } else {
            format!("/{}", stack.join("/"))
        }
    } else if stack.is_empty() {
        ".".to_string()
    } else {
        stack.join("/")
    }
}

fn strip_trailing_slash(path: &str) -> &str {
    if path == "/" {
        "/"
    } else {
        path.trim_end_matches('/')
    }
}
