use std::collections::{BTreeMap, BTreeSet};

use crate::config::RegistryConfigItem;
use crate::error::SchemaError;

/// Extracts `${ASCII_WORD}` environment variable names from `value`, preserving order.
pub fn extract_env_vars(value: &str) -> Vec<String> {
    let bytes = value.as_bytes();
    let mut vars = Vec::new();
    let mut i = 0;

    while i + 3 < bytes.len() {
        if bytes[i] == b'$' && bytes[i + 1] == b'{' {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && is_ascii_word(bytes[end]) {
                end += 1;
            }
            if end > start && end < bytes.len() && bytes[end] == b'}' {
                vars.push(value[start..end].to_string());
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }

    vars
}

/// Extracts all unique `${ENV_VAR}` references from a `RegistryConfigItem` (URL, params, headers).
pub fn extract_env_vars_from_registry_config(config: &RegistryConfigItem) -> BTreeSet<String> {
    let mut vars = BTreeSet::new();

    for v in extract_env_vars(config.url()) {
        vars.insert(v);
    }

    if let Some(params) = config.params() {
        for val in params.values() {
            for v in extract_env_vars(val) {
                vars.insert(v);
            }
        }
    }

    if let Some(headers) = config.headers() {
        for val in headers.values() {
            for v in extract_env_vars(val) {
                vars.insert(v);
            }
        }
    }

    vars
}

/// Validates that all `${ENV_VAR}` placeholders referenced by `config` resolve to non-empty values.
///
/// Uses a caller-supplied `lookup` closure so this crate remains zero-I/O and WASM-safe.
pub fn validate_registry_config<F>(
    registry_name: &str,
    config: &RegistryConfigItem,
    lookup: F,
) -> Result<(), SchemaError>
where
    F: Fn(&str) -> Option<String>,
{
    let required = extract_env_vars_from_registry_config(config);
    let missing: Vec<String> = required
        .into_iter()
        .filter(|var| lookup(var).is_none_or(|val| val.is_empty()))
        .collect();

    if !missing.is_empty() {
        return Err(SchemaError::MissingEnvVars {
            registry: registry_name.to_string(),
            missing,
        });
    }

    Ok(())
}

/// Expands all `${ASCII_WORD}` placeholders in `value` using `lookup` (missing vars become `""`).
pub fn expand_env_vars<F>(value: &str, lookup: F) -> String
where
    F: Fn(&str) -> Option<String>,
{
    let bytes = value.as_bytes();
    let mut out = String::with_capacity(value.len());
    let mut i = 0;

    while i < bytes.len() {
        if i + 3 < bytes.len() && bytes[i] == b'$' && bytes[i + 1] == b'{' {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && is_ascii_word(bytes[end]) {
                end += 1;
            }
            if end > start && end < bytes.len() && bytes[end] == b'}' {
                let key = &value[start..end];
                if let Some(val) = lookup(key) {
                    out.push_str(&val);
                }
                i = end + 1;
                continue;
            }
        }
        let ch = value[i..].chars().next().expect("valid UTF-8 boundary");
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

/// Returns `true` if a header should be included after environment variable expansion.
///
/// Mirrors `builder.ts:126-146`:
/// - Empty/whitespace-only expanded values are omitted.
/// - If `original_value` contains `${VAR}` placeholders, the header is omitted when
///   `expanded_value.trim()` equals `original_value` with all `${VAR}` stripped and trimmed
///   (e.g., `"Bearer ${MISSING}"` -> `"Bearer"` is omitted).
pub fn should_include_header(original_value: &str, expanded_value: &str) -> bool {
    let trimmed_expanded = expanded_value.trim();
    if trimmed_expanded.is_empty() {
        return false;
    }

    if !extract_env_vars(original_value).is_empty() {
        let template_without_vars = expand_env_vars(original_value, |_| None);
        return trimmed_expanded != template_without_vars.trim();
    }

    true
}

/// Builds a resolved registry URL by substituting `{name}`, optional `{style}`, expanding
/// `${ENV_VAR}` placeholders, and appending non-empty query parameters.
pub fn build_registry_url<F>(
    item: &str,
    registry_config: &RegistryConfigItem,
    style: Option<&str>,
    lookup: F,
) -> String
where
    F: Fn(&str) -> Option<String>,
{
    let mut base_url = registry_config.url().replacen("{name}", item, 1);
    if let Some(style) = style {
        if base_url.contains("{style}") {
            base_url = base_url.replacen("{style}", style, 1);
        }
    }
    base_url = expand_env_vars(&base_url, &lookup);

    let Some(params) = registry_config.params() else {
        return base_url;
    };

    let mut pairs = Vec::new();
    for (key, raw_value) in params {
        let expanded = expand_env_vars(raw_value, &lookup);
        if !expanded.is_empty() {
            pairs.push(format!(
                "{}={}",
                form_urlencode(key),
                form_urlencode(&expanded)
            ));
        }
    }

    if pairs.is_empty() {
        return base_url;
    }

    let separator = if base_url.contains('?') { '&' } else { '?' };
    format!("{base_url}{separator}{}", pairs.join("&"))
}

/// Builds resolved HTTP headers for a `RegistryConfigItem`, omitting headers whose
/// env var expansion produced an empty or template-only value.
pub fn build_registry_headers<F>(
    registry_config: &RegistryConfigItem,
    lookup: F,
) -> BTreeMap<String, String>
where
    F: Fn(&str) -> Option<String>,
{
    let mut headers = BTreeMap::new();
    let Some(raw_headers) = registry_config.headers() else {
        return headers;
    };

    for (key, raw_value) in raw_headers {
        let expanded = expand_env_vars(raw_value, &lookup);
        if should_include_header(raw_value, &expanded) {
            headers.insert(key.clone(), expanded);
        }
    }

    headers
}

fn is_ascii_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn form_urlencode(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len());

    for &b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push('%');
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0x0f) as usize] as char);
            }
        }
    }

    out
}
