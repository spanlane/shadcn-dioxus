//! Tailwind CSS class merging utilities for `shadcn-dioxus` components.
//!
//! Provides [`cn`], [`cn2`], and [`merge_classes`] backed by `tw_merge` so
//! component wrappers can compose base Tailwind v4 classes with caller-supplied
//! overrides deterministically.

/// Merges an iterator of Tailwind CSS class strings, resolving utility conflicts
/// in right-most-wins order.
///
/// Empty and whitespace-only entries are ignored.
#[must_use]
pub fn cn<I, S>(inputs: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut joined = String::new();
    for item in inputs {
        let trimmed = item.as_ref().trim();
        if trimmed.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(trimmed);
    }

    if joined.is_empty() {
        return joined;
    }

    let merged = tw_merge::merge::merge_classes(&joined);
    resolve_logical_collisions(&merged)
}

/// Ergonomic two-argument class merger for component wrappers combining a static
/// base class string with an optional caller override.
///
/// When `extra` is `None` or whitespace-only, `base` is returned directly as a
/// conflict-free fast path without invoking `tw_merge`.
#[must_use]
pub fn cn2(base: &str, extra: Option<&str>) -> String {
    let base = base.trim();
    let merged = match extra.map(str::trim).filter(|s| !s.is_empty()) {
        Some(extra) if !base.is_empty() => tw_merge::merge::tw_merge_slice(&[base, extra]),
        Some(extra) => tw_merge::merge::merge_classes(extra),
        None => return base.to_owned(),
    };
    resolve_logical_collisions(&merged)
}

/// Resolves right-most-wins collisions for Tailwind v4 logical directional utilities
/// (`ps-*`, `pe-*`, `ms-*`, `me-*`, `start-*`, `end-*`, `inset-s-*`, `inset-e-*`,
/// `text-start`/`text-end`) that `tw_merge 0.1` treats as unparsed tokens.
fn resolve_logical_collisions(classes: &str) -> String {
    let tokens: Vec<&str> = classes.split_whitespace().collect();
    if tokens.len() <= 1 {
        return classes.to_owned();
    }

    let keys: Vec<Option<(&str, &'static str)>> = tokens
        .iter()
        .map(|tok| logical_collision_key(tok))
        .collect();

    if !keys.iter().any(Option::is_some) {
        return classes.to_owned();
    }

    let mut out = Vec::with_capacity(tokens.len());
    for (idx, tok) in tokens.iter().enumerate() {
        if let Some(key) = keys[idx] {
            if keys[idx + 1..].iter().any(|later| *later == Some(key)) {
                continue;
            }
        }
        out.push(*tok);
    }
    out.join(" ")
}

fn logical_collision_key(token: &str) -> Option<(&str, &'static str)> {
    let mut bracket_depth = 0usize;
    let mut paren_depth = 0usize;
    let mut last_colon = None;
    for (idx, b) in token.bytes().enumerate() {
        match b {
            b'[' => bracket_depth += 1,
            b']' => bracket_depth = bracket_depth.saturating_sub(1),
            b'(' => paren_depth += 1,
            b')' => paren_depth = paren_depth.saturating_sub(1),
            b':' if bracket_depth == 0 && paren_depth == 0 => last_colon = Some(idx),
            _ => {}
        }
    }

    let (variant, raw) = match last_colon {
        Some(idx) => (&token[..idx], &token[idx + 1..]),
        None => ("", token),
    };
    let val = raw.trim_start_matches('!').trim_end_matches('!');

    let group = if val.starts_with("ps-") {
        "ps"
    } else if val.starts_with("pe-") {
        "pe"
    } else if val.starts_with("ms-") || val.starts_with("-ms-") {
        "ms"
    } else if val.starts_with("me-") || val.starts_with("-me-") {
        "me"
    } else if val.starts_with("start-")
        || val.starts_with("-start-")
        || val.starts_with("inset-s-")
        || val.starts_with("-inset-s-")
    {
        "inset-s"
    } else if val.starts_with("end-")
        || val.starts_with("-end-")
        || val.starts_with("inset-e-")
        || val.starts_with("-inset-e-")
    {
        "inset-e"
    } else if matches!(
        val,
        "text-start" | "text-end" | "text-left" | "text-right" | "text-center"
    ) {
        "text-align"
    } else {
        return None;
    };

    Some((variant, group))
}

/// Ergonomic slice-based class merger filtering empty and whitespace-only parts.
#[must_use]
pub fn merge_classes(parts: &[&str]) -> String {
    cn(parts.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_empty_and_whitespace_only_entries() {
        assert_eq!(cn(["", "   ", "\t\n"]), "");
        assert_eq!(cn(["  flex  ", "", "   ", "items-center"]), "flex items-center");
        assert_eq!(cn2("", None), "");
        assert_eq!(cn2("   ", Some("  ")), "");
        assert_eq!(cn2("flex", None), "flex");
        assert_eq!(cn2("  flex items-center  ", None), "flex items-center");
        assert_eq!(cn2("flex items-center", Some("")), "flex items-center");
        assert_eq!(cn2("", Some("flex")), "flex");
        assert_eq!(merge_classes(&["", "  ", "gap-2", ""]), "gap-2");
    }

    #[test]
    fn resolves_basic_and_tailwind_v4_collisions() {
        assert_eq!(cn(["px-2 py-1", "px-4"]), "py-1 px-4");
        assert_eq!(cn2("shadow-xs", Some("shadow-md")), "shadow-md");
        assert_eq!(cn(["outline-hidden", "outline"]), "outline");
        assert_eq!(cn(["bg-linear-to-r", "bg-linear-to-b"]), "bg-linear-to-b");
        assert_eq!(cn(["rounded-4xl", "rounded-md"]), "rounded-md");
        assert_eq!(merge_classes(&["px-2!", "px-4!"]), "px-4!");
        assert_eq!(cn(["ps-1.5 pe-2", "ps-3"]), "pe-2 ps-3");
        assert_eq!(cn2("ms-2", Some("-ms-1")), "-ms-1");
        assert_eq!(cn(["text-start", "text-end"]), "text-end");
        assert_eq!(cn(["sm:ps-2 ps-1.5", "ps-4"]), "sm:ps-2 ps-4");
    }

    #[test]
    fn preserves_unparsed_tailwind_v4_tokens_losslessly() {
        let merged = cn([
            "w-(--sidebar-width)",
            "has-[>svg]:px-3",
            "group-data-[disabled=true]:opacity-50",
            "px-4",
            "px-2",
        ]);
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        assert!(tokens.contains(&"w-(--sidebar-width)"), "got: {merged}");
        assert!(tokens.contains(&"has-[>svg]:px-3"), "got: {merged}");
        assert!(
            tokens.contains(&"group-data-[disabled=true]:opacity-50"),
            "got: {merged}"
        );
        assert!(tokens.contains(&"px-2"), "got: {merged}");
        assert!(!tokens.contains(&"px-4"), "got: {merged}");
    }
}
