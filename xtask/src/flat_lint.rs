//! Fail-closed CSSOM lint for flat-utility (non-CSSOM) style tables and component sources.
//!
//! Rejects unmitigated structural pseudo-elements (`after:`, `before:`), relational combinators
//! (`group-data-*`, `group-has-*`, `has-*`, `in-data-*`, `peer-*`), arbitrary descendant selectors
//! outside the documented icon allowlist, and unmapped CSS custom properties or `calc(...)`
//! expressions.

use std::fmt;

use anyhow::{Context, Result, bail};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::visit::Visit;

/// A single flat-utility lint violation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintViolation {
    pub context: String,
    pub token: String,
    pub reason: &'static str,
}

impl fmt::Display for LintViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: disallowed flat-utility token `{}` ({})",
            self.context, self.token, self.reason
        )
    }
}

/// Returns `true` when `token` belongs to the explicitly documented flat-utility allowlist:
/// - Deferred motion utilities (`animate-in`, `animate-out`, `animate-caret-blink`,
///   `animate-spin`, `animate-pulse`, `animate-bounce`, `animate-ping`, `animate-none[!]`),
///   optionally prefixed by flat state variants (never relational/pseudo variants).
/// - Deferred backdrop blur utilities (`backdrop-blur-*`, `supports-backdrop-filter:backdrop-blur-*`).
/// - Icon sizing/pointer utilities (`[&_svg]*`, `[&>svg]*`) covered by target icon default `size-4`.
#[must_use]
pub fn is_allowlisted_flat_token(token: &str) -> bool {
    if is_allowlisted_icon_token(token) {
        return true;
    }

    // Split variant chain outside `[...]`.
    let (variants, utility) = split_variant_chain(token);

    // Never allow relational/pseudo variants even in front of motion/blur utilities.
    if variants.iter().any(|v| is_disallowed_variant_prefix(v)) {
        return false;
    }

    let bare_utility = utility.trim_end_matches('!');
    if is_allowlisted_motion_utility(bare_utility) {
        return true;
    }

    if is_allowlisted_blur_utility(bare_utility) {
        return variants
            .iter()
            .all(|v| *v == "supports-backdrop-filter" || !is_disallowed_variant_prefix(v));
    }

    false
}

fn is_allowlisted_icon_token(token: &str) -> bool {
    if token.contains("(--") || token.contains("var(--") || token.contains("calc(") {
        return false;
    }
    matches!(
        token,
        "[&_svg]:pointer-events-none"
            | "[&_svg]:shrink-0"
            | "[&>svg]:pointer-events-none"
            | "[&>svg]:shrink-0"
    ) || (token.starts_with("[&_svg:not([class*='size-'])]:size-")
        || token.starts_with("[&>svg]:size-"))
}

fn is_allowlisted_motion_utility(utility: &str) -> bool {
    matches!(
        utility,
        "animate-in"
            | "animate-out"
            | "animate-caret-blink"
            | "animate-spin"
            | "animate-pulse"
            | "animate-bounce"
            | "animate-ping"
            | "animate-none"
    )
}

fn is_allowlisted_blur_utility(utility: &str) -> bool {
    utility == "backdrop-blur" || utility.starts_with("backdrop-blur-")
}

/// Checks a single whitespace-separated utility token for flat-utility compliance.
/// Returns `Some(reason)` if the token violates the fail-closed flat-utility contract.
#[must_use]
pub fn check_flat_token(token: &str) -> Option<&'static str> {
    let token = token.trim();
    if token.is_empty() {
        return None;
    }

    if is_allowlisted_flat_token(token) {
        return None;
    }

    // Check unmapped CSS variables, custom property declarations, calc(), and color functions.
    if token.contains("(--") {
        return Some("unmapped CSS custom property `(--*)`");
    }
    if token.contains("var(--") {
        return Some("unmapped CSS `var(--*)` reference");
    }
    if token.starts_with("[--") || token.contains(":[--") {
        return Some("CSS custom property declaration `[--*:*]`");
    }
    if token.contains("calc(") {
        return Some("unmapped CSS `calc(...)` expression");
    }
    if token.contains("color-mix(") {
        return Some("unsupported CSS `color-mix(...)` expression");
    }
    if token.contains("oklch(from") {
        return Some("unsupported relative `oklch(from ...)` expression");
    }
    if token.contains("--spacing(") {
        return Some("unexpanded Tailwind v4 `--spacing(...)` expression");
    }

    // Check variant prefixes (bracket-aware).
    let (variants, _utility) = split_variant_chain(token);
    for variant in &variants {
        if *variant == "after" || *variant == "before" {
            return Some("unmitigated structural pseudo-element `after:`/`before:`");
        }
        if variant.starts_with("group-data") || variant.starts_with("group-has") {
            return Some("unmitigated relational `group-data-*`/`group-has-*` combinator");
        }
        if variant.starts_with("group-") {
            return Some("unmitigated relational `group-*` combinator");
        }
        if variant.starts_with("has-") || variant.starts_with("not-has-") {
            return Some("unmitigated `:has()` selector (`has-*`)");
        }
        if variant.starts_with("in-data") {
            return Some("unmitigated ancestor `in-data-*` combinator");
        }
        if variant.starts_with("peer-") {
            return Some("unmitigated sibling `peer-*` combinator");
        }
        if *variant == "**" || *variant == "*" {
            return Some("unmitigated descendant/child combinator (`**:`/`*:`)");
        }
        if variant.starts_with("[&") || variant.starts_with("[.") || variant.starts_with("[*") {
            return Some("unmitigated arbitrary CSS selector variant");
        }
        if variant.starts_with('@') {
            return Some("unsupported `@container` query variant");
        }
    }

    None
}

fn is_disallowed_variant_prefix(variant: &str) -> bool {
    variant == "after"
        || variant == "before"
        || variant.starts_with("group-")
        || variant.starts_with("has-")
        || variant.starts_with("not-has-")
        || variant.starts_with("in-data")
        || variant.starts_with("peer-")
        || variant == "**"
        || variant == "*"
        || variant.starts_with("[&")
        || variant.starts_with("[.")
        || variant.starts_with("[*")
        || variant.starts_with('@')
}

/// Splits a Tailwind token into `(variant_prefixes, base_utility)` ignoring `:` inside `[...]`
/// and `(...)`.
#[must_use]
pub fn split_variant_chain(token: &str) -> (Vec<&str>, &str) {
    let mut variants = Vec::new();
    let mut bracket_depth = 0usize;
    let mut paren_depth = 0usize;
    let mut start = 0usize;

    for (idx, b) in token.bytes().enumerate() {
        match b {
            b'[' => bracket_depth += 1,
            b']' => bracket_depth = bracket_depth.saturating_sub(1),
            b'(' => paren_depth += 1,
            b')' => paren_depth = paren_depth.saturating_sub(1),
            b':' if bracket_depth == 0 && paren_depth == 0 => {
                variants.push(&token[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }

    (variants, &token[start..])
}

/// Lints a flat utility class string and returns all violations.
#[must_use]
pub fn lint_class_string(context: &str, classes: &str) -> Vec<LintViolation> {
    let mut violations = Vec::new();
    for segment in strip_interpolations(classes) {
        for token in segment.split_whitespace() {
            if let Some(reason) = check_flat_token(token) {
                violations.push(LintViolation {
                    context: context.to_string(),
                    token: token.to_string(),
                    reason,
                });
            }
        }
    }
    violations
}

/// Fails if any token in `classes` violates the flat-utility contract.
pub fn verify_class_string(context: &str, classes: &str) -> Result<()> {
    let violations = lint_class_string(context, classes);
    if violations.is_empty() {
        return Ok(());
    }
    let summary: Vec<String> = violations.iter().map(ToString::to_string).collect();
    bail!(
        "flat-utility lint failed with {} violation(s):\n  - {}",
        violations.len(),
        summary.join("\n  - ")
    );
}

/// Lints all class-bearing string literals in a Rust source file (including inside `rsx!` macros),
/// skipping attributes (`#[...]`) and non-class inline CSS style/URL strings.
pub fn lint_rust_source(file_label: &str, source: &str) -> Result<Vec<LintViolation>> {
    let file = syn::parse_file(source)
        .with_context(|| format!("failed to parse `{file_label}` during flat-utility lint"))?;

    let mut collector = StringLiteralCollector::default();
    collector.visit_file(&file);

    let mut violations = Vec::new();
    for (line, value) in collector.literals {
        if !looks_like_class_literal(&value) {
            continue;
        }
        let ctx = format!("{file_label}:{line}");
        violations.extend(lint_class_string(&ctx, &value));
    }

    Ok(violations)
}

/// Heuristic distinguishing Tailwind class strings from inline CSS `style` strings, URLs,
/// format patterns, and plain prose.
///
/// Any string that contains a flat-utility trigger (`after:`, `before:`, `group-data`, `has-`,
/// `(--`, `calc(`) is checked unless it is clearly a CSS inline declaration (`prop: value;`),
/// URL (`http://`/`https://`), or SVG path/xmlns string.
pub fn looks_like_class_literal(s: &str) -> bool {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return false;
    }
    // Skip URLs and XML namespaces.
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return false;
    }
    // Skip inline CSS style declarations like `width: 100%; --gap: 2; gap: 0.5rem;` or `transform: translateX(...)`.
    if trimmed.contains("; ") || trimmed.ends_with(';') {
        return false;
    }
    if trimmed.starts_with("--") && trimmed.contains(": ") {
        return false;
    }
    if trimmed.starts_with("transform:")
        || trimmed.starts_with("width:")
        || trimmed.starts_with("height:")
        || trimmed.starts_with("min-width:")
        || trimmed.starts_with("max-height:")
    {
        return false;
    }
    // Skip CSS attribute selectors like `[data-slot="input-group"]`.
    if trimmed.starts_with("[data-") && trimmed.ends_with(']') {
        return false;
    }
    true
}

/// Removes balanced `{...}` format interpolations from a Dioxus string literal so only static
/// class segments are tokenized.
fn strip_interpolations(input: &str) -> Vec<&str> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'{' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                i += 2;
                continue;
            }
            if let Some(close) = find_closing_brace(bytes, i) {
                if start < i {
                    out.push(&input[start..i]);
                }
                i = close + 1;
                start = i;
                continue;
            }
            break;
        }
        i += 1;
    }

    if start < input.len() {
        out.push(&input[start..]);
    }

    out
}

fn find_closing_brace(bytes: &[u8], open_idx: usize) -> Option<usize> {
    let mut i = open_idx + 1;
    let mut depth = 1usize;
    let mut in_quote = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_quote = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => in_quote = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

#[derive(Default)]
struct StringLiteralCollector {
    literals: Vec<(usize, String)>,
}

impl StringLiteralCollector {
    fn visit_token_stream(&mut self, stream: TokenStream) {
        let mut iter = stream.into_iter().peekable();
        while let Some(tt) = iter.next() {
            match tt {
                TokenTree::Punct(ref p) if p.as_char() == '#' => {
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
                TokenTree::Group(g) => self.visit_token_stream(g.stream()),
                TokenTree::Literal(lit) => {
                    let raw = lit.to_string();
                    if raw.starts_with('"') || raw.starts_with("r\"") || raw.starts_with("r#") {
                        if let Ok(lit_str) = syn::parse_str::<syn::LitStr>(&raw) {
                            self.literals.push((lit.span().start().line, lit_str.value()));
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for StringLiteralCollector {
    fn visit_attribute(&mut self, _attr: &'ast syn::Attribute) {}

    fn visit_lit_str(&mut self, lit_str: &'ast syn::LitStr) {
        self.literals
            .push((lit_str.span().start().line, lit_str.value()));
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.visit_token_stream(mac.tokens.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_clean_flat_utilities_and_documented_allowlist() {
        let clean = "inline-flex items-center rounded-md bg-primary text-primary-foreground \
                     dark:bg-input/30 data-[size=default]:size-4 data-checked:translate-x-[14px] \
                     aria-invalid:border-destructive data-open:animate-in data-closed:animate-out \
                     supports-backdrop-filter:backdrop-blur-xs [&_svg]:pointer-events-none \
                     [&_svg]:shrink-0 [&>svg]:size-3.5";
        assert!(
            lint_class_string("clean", clean).is_empty(),
            "expected zero violations, got: {:?}",
            lint_class_string("clean", clean)
        );
    }

    #[test]
    fn rejects_unmitigated_after_before_group_data_has_and_css_vars() {
        for (bad_token, expected_substr) in [
            ("after:absolute", "after:"),
            ("before:bg-border", "after:"),
            ("focus-visible:after:border-ring", "after:"),
            ("w-(--foo)", "(--*)"),
            ("h-(--cell-size)", "(--*)"),
            ("translate-x-[calc(100%-2px)]", "calc("),
            ("group-data-[size=sm]/switch:size-3", "group-data"),
            ("has-[>svg]:px-3", "has-*"),
            ("in-data-[slot=card-content]:bg-transparent", "in-data"),
            ("peer-disabled:opacity-50", "peer-*"),
        ] {
            let err = verify_class_string("neg_test", bad_token)
                .expect_err(&format!("expected lint failure for `{bad_token}`"));
            let msg = err.to_string();
            assert!(
                msg.contains(bad_token) && msg.contains(expected_substr),
                "unexpected error for `{bad_token}`: {msg}"
            );
        }
    }

    #[test]
    fn rejects_disallowed_tokens_inside_rust_and_rsx_source() {
        let bad_rust = r#"
            const BAD: &str = "flex after:absolute w-(--foo)";
            fn demo() {
                let _ = rsx! {
                    div { class: "group-data-[size=sm]/switch:size-3" }
                };
            }
        "#;
        let violations = lint_rust_source("bad.rs", bad_rust).expect("parse should succeed");
        assert_eq!(violations.len(), 3, "violations: {violations:?}");
    }
}
