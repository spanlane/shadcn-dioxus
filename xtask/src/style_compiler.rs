//! 8-style `.cn-*` CSS parser, lossless Rust `syn`/`rsx!` expander, and Blitz auditor.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::ops::Range;
use std::path::Path;

use anyhow::{Context, Result, bail};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::visit::Visit;

/// All 8 canonical shadcn styles `(name, label)`.
pub const STYLES: &[(&str, &str)] = &[
    ("vega", "Vega"),
    ("nova", "Nova"),
    ("maia", "Maia"),
    ("lyra", "Lyra"),
    ("mira", "Mira"),
    ("luma", "Luma"),
    ("sera", "Sera"),
    ("rhea", "Rhea"),
];

/// Runtime/CLI marker classes preserved verbatim during build-time `.cn-*` expansion.
pub const ALLOWLISTED_CN_MARKERS: &[&str] = &[
    "cn-menu-target",
    "cn-menu-translucent",
    "cn-rtl-flip",
    "cn-font-heading",
    "cn-logical-sides",
    "cn-chart",
];

/// Parsed `.cn-*` rule map for a single style sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleMap {
    pub name: String,
    pub rules: BTreeMap<String, String>,
    pub skipped_selectors: Vec<String>,
}

/// Blitz compatibility and normalization audit counts for a single style sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleAuditReport {
    pub style: String,
    pub rule_count: usize,
    pub skipped_selectors: Vec<String>,
    pub has_variant_count: usize,
    pub raw_has_count: usize,
    pub relative_oklch_count: usize,
    pub backdrop_blur_count: usize,
    pub normalized_invalid_count: usize,
    pub normalized_disabled_count: usize,
}

/// Parses a vendored `style-<name>.css` sheet into a [`StyleMap`].
pub fn parse_style_css(style_name: &str, css: &str) -> Result<StyleMap> {
    let stripped = strip_css_comments(css)?;
    let inner = unwrap_outer_style_block(&stripped)?;

    let mut rules: BTreeMap<String, String> = BTreeMap::new();
    let mut skipped_selectors: Vec<String> = Vec::new();

    for (selector, body) in parse_css_rules(inner)? {
        if let Some(cn_key) = parse_plain_cn_selector(&selector) {
            let apply_classes = extract_apply_classes(&body);
            if apply_classes.is_empty() {
                continue;
            }
            let normalized = normalize_monoxus_selectors(&apply_classes);
            if let Some(existing) = rules.get_mut(cn_key) {
                *existing = format!("{normalized} {existing}");
            } else {
                rules.insert(cn_key.to_string(), normalized);
            }
        } else {
            skipped_selectors.push(selector);
        }
    }

    Ok(StyleMap {
        name: style_name.to_string(),
        rules,
        skipped_selectors,
    })
}

/// Loads and parses `<styles_dir>/style-<style_name>.css`.
pub fn load_style_map(styles_dir: &Path, style_name: &str) -> Result<StyleMap> {
    let path = styles_dir.join(format!("style-{style_name}.css"));
    let css = std::fs::read_to_string(&path)
        .with_context(|| format!("failed to read style CSS at {}", path.display()))?;
    parse_style_css(style_name, &css)
}

/// Losslessly expands `.cn-*` tokens in Rust source string literals (including inside `rsx!` and
/// other macro invocations) while preserving comments, formatting, attributes, `{...}`
/// interpolations, raw string styles, and allowlisted markers.
pub fn expand_rust_source(source: &str, style_map: &StyleMap) -> Result<String> {
    let file = syn::parse_file(source).context("failed to parse Rust source with syn")?;

    let mut collector = CnLiteralCollector::default();
    collector.visit_file(&file);

    let mut seen_ranges: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();

    for (range, value) in collector.literals {
        if !seen_ranges.insert((range.start, range.end)) {
            continue;
        }
        if !contains_cn_token(&value) {
            continue;
        }
        if range.start > range.end
            || range.end > source.len()
            || !source.is_char_boundary(range.start)
            || !source.is_char_boundary(range.end)
        {
            bail!(
                "invalid literal byte range {}..{} for source length {}",
                range.start,
                range.end,
                source.len()
            );
        }

        let expanded = expand_literal_value(&value, style_map);
        if expanded == value {
            continue;
        }

        let orig_literal = &source[range.start..range.end];
        let replacement = encode_rust_string_literal(orig_literal, &expanded);
        edits.push((range, replacement));
    }

    edits.sort_by(|a, b| b.0.start.cmp(&a.0.start));

    let mut out = source.to_string();
    for (range, replacement) in edits {
        out.replace_range(range, &replacement);
    }

    verify_no_leaked_cn_tokens(&out)?;
    Ok(out)
}

/// Fail-closed verifier ensuring zero non-allowlisted `cn-*` tokens remain in any non-attribute
/// string literal (including inside macro token streams).
pub fn verify_no_leaked_cn_tokens(source: &str) -> Result<()> {
    let file = syn::parse_file(source)
        .context("failed to parse Rust source during cn-* leak verification")?;

    let mut collector = CnLiteralCollector::default();
    collector.visit_file(&file);

    for (_range, value) in collector.literals {
        for token in find_cn_tokens(&value) {
            if !is_allowlisted_marker(token) {
                bail!("leaked non-allowlisted cn-* token `{token}` in string literal");
            }
        }
    }

    Ok(())
}

/// Computes Blitz compatibility and normalization audit metrics on a style CSS sheet.
pub fn audit_style_css(style_name: &str, css: &str) -> Result<StyleAuditReport> {
    let stripped = strip_css_comments(css)?;
    let parsed = parse_style_css(style_name, css)?;

    let has_variant_count = stripped
        .split_whitespace()
        .filter(|tok| tok.contains("has-"))
        .count();
    let raw_has_count = stripped.matches(":has(").count();
    let relative_oklch_count =
        stripped.matches("oklch(from ").count() + stripped.matches("oklch(from_").count();
    let backdrop_blur_count = stripped.matches("backdrop-blur").count();
    let normalized_invalid_count = stripped.matches("data-[invalid=true]").count();
    let normalized_disabled_count = stripped.matches("group-data-[disabled=true]").count();

    Ok(StyleAuditReport {
        style: style_name.to_string(),
        rule_count: parsed.rules.len(),
        skipped_selectors: parsed.skipped_selectors,
        has_variant_count,
        raw_has_count,
        relative_oklch_count,
        backdrop_blur_count,
        normalized_invalid_count,
        normalized_disabled_count,
    })
}

// ---------------------------------------------------------------------------
// CSS parsing helpers
// ---------------------------------------------------------------------------

fn strip_css_comments(css: &str) -> Result<String> {
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0;
    let mut quote: Option<u8> = None;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' && i + 1 < bytes.len() {
                let end = next_char_end(css, i + 1);
                out.push_str(&css[i..end]);
                i = end;
                continue;
            }
            if b == q {
                quote = None;
            }
            let end = next_char_end(css, i);
            out.push_str(&css[i..end]);
            i = end;
            continue;
        }

        if b == b'\'' || b == b'"' {
            quote = Some(b);
            out.push(b as char);
            i += 1;
            continue;
        }

        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            let mut closed = false;
            while i + 1 < bytes.len() {
                if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                bail!("unterminated /* ... */ block comment in style CSS");
            }
            continue;
        }

        let end = next_char_end(css, i);
        out.push_str(&css[i..end]);
        i = end;
    }

    Ok(out)
}

fn unwrap_outer_style_block(css: &str) -> Result<&str> {
    let trimmed = css.trim();
    if !trimmed.starts_with(".style-") {
        return Ok(trimmed);
    }

    let Some(open_idx) = find_unquoted_byte(trimmed, 0, b'{') else {
        return Ok(trimmed);
    };
    let header = trimmed[..open_idx].trim();
    if !is_outer_style_selector(header) {
        return Ok(trimmed);
    }

    let close_idx = find_matching_brace(trimmed, open_idx)
        .context("unclosed outer `.style-* { ... }` block in style CSS")?;
    Ok(&trimmed[open_idx + 1..close_idx])
}

fn is_outer_style_selector(header: &str) -> bool {
    let Some(name) = header.strip_prefix(".style-") else {
        return false;
    };
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn parse_css_rules(css: &str) -> Result<Vec<(String, String)>> {
    let bytes = css.as_bytes();
    let mut rules = Vec::new();
    let mut pos = 0;

    while pos < bytes.len() {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }

        let Some(open_idx) = find_unquoted_byte(css, pos, b'{') else {
            let trailing = css[pos..].trim();
            if trailing.is_empty() {
                break;
            }
            bail!("unexpected trailing CSS without rule block: `{trailing}`");
        };

        let selector = css[pos..open_idx].trim().to_string();
        let close_idx = find_matching_brace(css, open_idx)
            .with_context(|| format!("unclosed CSS rule block for selector `{selector}`"))?;
        let body = css[open_idx + 1..close_idx].to_string();
        if !selector.is_empty() {
            rules.push((selector, body));
        }
        pos = close_idx + 1;
    }

    Ok(rules)
}

fn find_unquoted_byte(s: &str, start: usize, target: u8) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = start;
    let mut quote: Option<u8> = None;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }

        if b == b'\'' || b == b'"' {
            quote = Some(b);
            i += 1;
            continue;
        }
        if b == target {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn find_matching_brace(s: &str, open_idx: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = open_idx + 1;
    let mut depth: usize = 1;
    let mut quote: Option<u8> = None;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }

        if b == b'\'' || b == b'"' {
            quote = Some(b);
            i += 1;
            continue;
        }
        if b == b'{' {
            depth += 1;
        } else if b == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn parse_plain_cn_selector(selector: &str) -> Option<&str> {
    let class_name = selector.strip_prefix('.')?;
    if is_plain_cn_class(class_name) {
        Some(class_name)
    } else {
        None
    }
}

fn is_plain_cn_class(token: &str) -> bool {
    let Some(rest) = token.strip_prefix("cn-") else {
        return false;
    };
    !rest.is_empty() && rest.bytes().all(is_cn_ident_byte)
}

fn is_cn_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn extract_apply_classes(body: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut search_from = 0;

    while let Some(rel_idx) = body[search_from..].find("@apply") {
        let start = search_from + rel_idx + "@apply".len();
        let bytes = body.as_bytes();
        // Ensure `@apply` is followed by whitespace (not e.g. `@apply-foo`).
        if start < bytes.len() && !bytes[start].is_ascii_whitespace() {
            search_from = start;
            continue;
        }

        let end = find_unquoted_byte(body, start, b';').unwrap_or(body.len());
        let collapsed: Vec<&str> = body[start..end].split_whitespace().collect();
        if !collapsed.is_empty() {
            parts.push(collapsed.join(" "));
        }

        search_from = if end < body.len() { end + 1 } else { body.len() };
    }

    parts.join(" ")
}

fn normalize_monoxus_selectors(classes: &str) -> String {
    classes
        .replace("data-[invalid=true]", "data-invalid")
        .replace("group-data-[disabled=true]", "group-data-disabled")
}

fn next_char_end(s: &str, byte_idx: usize) -> usize {
    let ch = s[byte_idx..].chars().next().expect("valid char boundary");
    byte_idx + ch.len_utf8()
}

// ---------------------------------------------------------------------------
// AST / TokenStream literal collection
// ---------------------------------------------------------------------------

#[derive(Default)]
struct CnLiteralCollector {
    literals: Vec<(Range<usize>, String)>,
}

impl CnLiteralCollector {
    fn record(&mut self, range: Range<usize>, value: String) {
        self.literals.push((range, value));
    }

    fn visit_token_stream(&mut self, stream: TokenStream) {
        let mut iter = stream.into_iter().peekable();
        while let Some(tt) = iter.next() {
            match tt {
                TokenTree::Punct(ref p) if p.as_char() == '#' => {
                    // Skip outer `#[...]` and inner `#![...]` attributes inside macro bodies.
                    if matches!(iter.peek(), Some(TokenTree::Punct(p2)) if p2.as_char() == '!') {
                        let _ = iter.next();
                    }
                    if matches!(
                        iter.peek(),
                        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket
                    ) {
                        let _ = iter.next();
                    }
                }
                TokenTree::Group(group) => {
                    self.visit_token_stream(group.stream());
                }
                TokenTree::Literal(lit) => {
                    let raw = lit.to_string();
                    if is_rust_string_literal_syntax(&raw) {
                        if let Ok(lit_str) = syn::parse_str::<syn::LitStr>(&raw) {
                            self.record(lit.span().byte_range(), lit_str.value());
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for CnLiteralCollector {
    fn visit_attribute(&mut self, _attr: &'ast syn::Attribute) {
        // Never inspect or mutate attribute literals (`#[doc = ...]`, `#[cfg(...)]`, `#[props(...)]`).
    }

    fn visit_lit_str(&mut self, lit_str: &'ast syn::LitStr) {
        self.record(lit_str.span().byte_range(), lit_str.value());
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.visit_token_stream(mac.tokens.clone());
    }
}

fn is_rust_string_literal_syntax(raw: &str) -> bool {
    raw.starts_with('"') || raw.starts_with("r\"") || raw.starts_with("r#")
}

// ---------------------------------------------------------------------------
// Token detection, Dioxus format splitting, tw_merge expansion, re-encoding
// ---------------------------------------------------------------------------

fn is_allowlisted_marker(token: &str) -> bool {
    ALLOWLISTED_CN_MARKERS.contains(&token)
}

fn contains_cn_token(s: &str) -> bool {
    !find_cn_tokens(s).is_empty()
}

fn find_cn_tokens(s: &str) -> Vec<&str> {
    let bytes = s.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;

    while i + 3 < bytes.len() {
        if &bytes[i..i + 3] == b"cn-" {
            let left_ok = i == 0 || !is_cn_ident_byte(bytes[i - 1]);
            if left_ok && is_cn_ident_byte(bytes[i + 3]) {
                let mut end = i + 3;
                while end < bytes.len() && is_cn_ident_byte(bytes[end]) {
                    end += 1;
                }
                found.push(&s[i..end]);
                i = end;
                continue;
            }
        }
        i += 1;
    }

    found
}

#[derive(Debug, PartialEq, Eq)]
enum FormatSegment<'a> {
    Static(&'a str),
    Interpolation(&'a str),
}

fn split_format_segments(input: &str) -> Vec<FormatSegment<'_>> {
    let bytes = input.as_bytes();
    let mut segments = Vec::new();
    let mut static_start = 0;
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                // Escaped `{{` stays inside static text.
                if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                    i += 2;
                    continue;
                }

                // Scan for balanced closing `}` respecting nested braces and string literals.
                if let Some(close_idx) = find_interpolation_end(input, i) {
                    if static_start < i {
                        segments.push(FormatSegment::Static(&input[static_start..i]));
                    }
                    segments.push(FormatSegment::Interpolation(&input[i..=close_idx]));
                    i = close_idx + 1;
                    static_start = i;
                } else {
                    // Unbalanced `{`: leave the remainder as static text.
                    break;
                }
            }
            b'}' => {
                // Escaped `}}` stays inside static text.
                if i + 1 < bytes.len() && bytes[i + 1] == b'}' {
                    i += 2;
                    continue;
                }
                i += 1;
            }
            _ => {
                i = next_char_end(input, i);
            }
        }
    }

    if static_start < input.len() {
        segments.push(FormatSegment::Static(&input[static_start..]));
    }

    segments
}

fn find_interpolation_end(s: &str, open_idx: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = open_idx + 1;
    let mut depth: usize = 1;
    let mut in_double_quote = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_double_quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_double_quote = false;
            }
            i += 1;
            continue;
        }

        match b {
            b'"' => {
                in_double_quote = true;
                i += 1;
            }
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    None
}

fn expand_literal_value(value: &str, style_map: &StyleMap) -> String {
    let segments = split_format_segments(value);
    let mut out = String::with_capacity(value.len());

    for (idx, seg) in segments.iter().enumerate() {
        match seg {
            FormatSegment::Interpolation(expr) => out.push_str(expr),
            FormatSegment::Static(static_part) => {
                if !contains_cn_token(static_part) {
                    out.push_str(static_part);
                    continue;
                }

                let prev_is_interp =
                    idx > 0 && matches!(segments[idx - 1], FormatSegment::Interpolation(_));
                let next_is_interp = idx + 1 < segments.len()
                    && matches!(segments[idx + 1], FormatSegment::Interpolation(_));
                let had_leading_ws = static_part.starts_with(char::is_whitespace);
                let had_trailing_ws = static_part.ends_with(char::is_whitespace);

                let expanded = expand_static_class_segment(static_part, style_map);
                if expanded.is_empty() {
                    if prev_is_interp && next_is_interp && (had_leading_ws || had_trailing_ws) {
                        out.push(' ');
                    }
                } else {
                    if prev_is_interp && had_leading_ws {
                        out.push(' ');
                    }
                    out.push_str(&expanded);
                    if next_is_interp && had_trailing_ws {
                        out.push(' ');
                    }
                }
            }
        }
    }

    out
}

fn expand_static_class_segment(segment: &str, style_map: &StyleMap) -> String {
    let mut allowlisted: Vec<&str> = Vec::new();
    let mut expanded_parts: Vec<&str> = Vec::new();
    let mut component_parts: Vec<&str> = Vec::new();

    for token in segment.split_whitespace() {
        if is_allowlisted_marker(token) {
            allowlisted.push(token);
        } else if is_plain_cn_class(token) {
            if let Some(rule_classes) = style_map.rules.get(token) {
                expanded_parts.push(rule_classes.as_str());
            }
            // Unmatched non-allowlisted `cn-*` tokens are stripped.
        } else {
            component_parts.push(token);
        }
    }

    let expanded_joined = expanded_parts.join(" ");
    let component_joined = component_parts.join(" ");

    let merged = match (expanded_joined.is_empty(), component_joined.is_empty()) {
        (false, false) => {
            tw_merge::merge::tw_merge_slice(&[expanded_joined.as_str(), component_joined.as_str()])
        }
        (false, true) => tw_merge::merge::tw_merge_slice(&[expanded_joined.as_str()]),
        (true, false) => tw_merge::merge::tw_merge_slice(&[component_joined.as_str()]),
        (true, true) => String::new(),
    };

    let mut final_parts: Vec<&str> = Vec::new();
    if !merged.is_empty() {
        final_parts.extend(merged.split_whitespace());
    }
    final_parts.extend(allowlisted);
    final_parts.join(" ")
}

fn encode_rust_string_literal(orig_literal: &str, new_value: &str) -> String {
    if let Some(after_r) = orig_literal.strip_prefix('r') {
        if after_r.starts_with('"') || after_r.starts_with('#') {
            let orig_hashes = after_r.bytes().take_while(|&b| b == b'#').count();
            let mut hashes = orig_hashes;
            loop {
                let mut closing = String::with_capacity(1 + hashes);
                closing.push('"');
                for _ in 0..hashes {
                    closing.push('#');
                }
                if !new_value.contains(&closing) {
                    let mut out = String::with_capacity(new_value.len() + 3 + hashes * 2);
                    out.push('r');
                    for _ in 0..hashes {
                        out.push('#');
                    }
                    out.push('"');
                    out.push_str(new_value);
                    out.push('"');
                    for _ in 0..hashes {
                        out.push('#');
                    }
                    return out;
                }
                hashes += 1;
            }
        }
    }

    encode_quoted_rust_str(new_value)
}

fn encode_quoted_rust_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{{{:x}}}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn vendored_styles_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../crates/registry/styles")
    }

    #[test]
    fn parses_all_8_vendored_styles_and_normalizes_monoxus_selectors() {
        let styles_dir = vendored_styles_dir();

        for (style_name, _label) in STYLES {
            let map = load_style_map(&styles_dir, style_name)
                .unwrap_or_else(|e| panic!("failed to load style `{style_name}`: {e}"));

            assert!(
                (419..=431).contains(&map.rules.len()),
                "style `{style_name}` expected 419..=431 rules, got {}",
                map.rules.len()
            );

            for (key, classes) in &map.rules {
                assert!(
                    !classes.contains("data-[invalid=true]"),
                    "style `{style_name}` rule `{key}` still contains unnormalized data-[invalid=true]"
                );
                assert!(
                    !classes.contains("group-data-[disabled=true]"),
                    "style `{style_name}` rule `{key}` still contains unnormalized group-data-[disabled=true]"
                );
            }

            if *style_name == "vega" {
                assert!(
                    map.skipped_selectors.iter().any(|s| {
                        s.contains("cn-card-content:has") && s.contains("questionnaire-choices")
                    }),
                    "vega should skip pseudo-qualified questionnaire-choices :has selector, got: {:?}",
                    map.skipped_selectors
                );
            }

            let css_path = styles_dir.join(format!("style-{style_name}.css"));
            let raw_css = std::fs::read_to_string(&css_path).expect("read raw style css");
            let report = audit_style_css(style_name, &raw_css).expect("audit style css");
            assert_eq!(report.style, *style_name);
            assert_eq!(report.rule_count, map.rules.len());
            assert_eq!(report.skipped_selectors, map.skipped_selectors);
            assert!(report.has_variant_count > 100);
            assert!(report.raw_has_count >= 5);
            assert!(report.relative_oklch_count >= 4);
            assert!(report.backdrop_blur_count >= 1);
            assert_eq!(report.normalized_invalid_count, 1);
            assert_eq!(report.normalized_disabled_count, 4);
        }
    }

    #[test]
    fn parse_style_css_prepends_duplicate_rules_and_handles_multiple_apply() {
        let css = r#"
        .style-custom {
            /* comment */
            .cn-item {
                @apply px-2 py-1;
                @apply text-sm;
            }
            .cn-item {
                @apply rounded-md;
            }
            .cn-item:has(> svg) {
                @apply gap-2;
            }
        }
        "#;

        let map = parse_style_css("custom", css).expect("parse custom css");
        assert_eq!(
            map.rules.get("cn-item").map(String::as_str),
            Some("rounded-md px-2 py-1 text-sm")
        );
        assert_eq!(map.skipped_selectors, vec![".cn-item:has(> svg)"]);
    }

    #[test]
    fn expands_rsx_with_interpolation_tw_merge_comments_and_raw_strings() {
        let mut rules = BTreeMap::new();
        rules.insert("cn-button".to_string(), "px-4 py-2 rounded-md".to_string());
        let style_map = StyleMap {
            name: "test".to_string(),
            rules,
            skipped_selectors: Vec::new(),
        };

        let src = r####"
// Leading comment must remain intact.
#[doc = "cn-button"]
#[cfg(not(target_arch = "wasm32"))]
pub fn Demo(extra: String) -> Element {
    // Inline comment before rsx!
    let raw = r#"cn-button px-8"#;
    let markers = "cn-menu-target cn-menu-translucent cn-rtl-flip cn-font-heading cn-logical-sides";
    let stripped = "cn-nonexistent flex";
    let escaped = "cn-button {{literal}}";
    rsx! {
        div {
            class: "cn-button px-8 cn-menu-target {extra}",
            "hello"
        }
    }
}
"####;

        let out = expand_rust_source(src, &style_map).expect("expand rust source");

        // Comments preserved
        assert!(out.contains("// Leading comment must remain intact."));
        assert!(out.contains("// Inline comment before rsx!"));

        // Attributes untouched
        assert!(out.contains(r#"#[doc = "cn-button"]"#));
        assert!(out.contains(r#"#[cfg(not(target_arch = "wasm32"))]"#));

        // Raw string preserved & tw_merge override applied (px-8 overrides px-4)
        assert!(
            out.contains(r##"let raw = r#"py-2 rounded-md px-8"#;"##),
            "unexpected raw output:\n{out}"
        );

        // All 5 allowlisted markers preserved verbatim
        assert!(out.contains(
            r#"let markers = "cn-menu-target cn-menu-translucent cn-rtl-flip cn-font-heading cn-logical-sides";"#
        ));

        // Unmatched non-allowlisted cn-* stripped
        assert!(
            out.contains(r#"let stripped = "flex";"#),
            "unexpected stripped output:\n{out}"
        );

        // Escaped `{{literal}}` preserved
        assert!(
            out.contains(r#"let escaped = "px-4 py-2 rounded-md {{literal}}";"#),
            "unexpected escaped output:\n{out}"
        );

        // rsx! interpolation `{extra}` preserved, tw_merge override applied, allowlisted marker kept
        assert!(
            out.contains(r#"class: "py-2 rounded-md px-8 cn-menu-target {extra}","#),
            "unexpected rsx output:\n{out}"
        );

        // Output passes leak check
        verify_no_leaked_cn_tokens(&out).expect("expanded source should have zero leaked cn-*");
    }

    #[test]
    fn expands_against_real_vega_style_map() {
        let map = load_style_map(&vendored_styles_dir(), "vega").expect("load vega");
        let src = r#"
pub fn Btn(extra: String) -> Element {
    rsx! {
        button {
            class: "cn-button cn-button-size-default px-8 {extra}",
        }
    }
}
"#;
        let out = expand_rust_source(src, &map).expect("expand with vega");
        assert!(!out.contains("cn-button"));
        assert!(out.contains("px-8"));
        assert!(!out.contains("px-2.5"));
        assert!(out.contains("{extra}"));
    }

    #[test]
    fn verify_no_leaked_cn_tokens_catches_leaks_and_ignores_attributes_and_allowlist() {
        let clean = r#"
#[doc = "cn-button"]
pub fn ok() {
    let _a = "cn-menu-target cn-menu-translucent cn-rtl-flip cn-font-heading cn-logical-sides";
    let _b = "flex items-center";
}
"#;
        verify_no_leaked_cn_tokens(clean).expect("allowlisted + doc attr must pass");

        let leaked_expr = r#"
pub fn bad() {
    let _x = "flex cn-leaked-class";
}
"#;
        let err = verify_no_leaked_cn_tokens(leaked_expr).unwrap_err();
        assert!(
            err.to_string().contains("cn-leaked-class"),
            "error should name leaked token, got: {err}"
        );

        let leaked_macro = r#"
pub fn bad_macro() {
    let _x = rsx! { div { class: "cn-macro-leak" } };
}
"#;
        let err = verify_no_leaked_cn_tokens(leaked_macro).unwrap_err();
        assert!(
            err.to_string().contains("cn-macro-leak"),
            "error should name leaked macro token, got: {err}"
        );
    }
}
