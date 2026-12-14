use std::ops::Range;

use anyhow::{Context, Result, bail};
use syn::visit::Visit;

use crate::transformers::{
    FormatSegment, LiteralCollector, apply_byte_edits, encode_rust_string_literal,
    find_last_top_level_colon, split_format_segments,
};

/// 38 physical-to-logical Tailwind class mappings in exact specificity order
/// (verbatim from upstream `transform-rtl.ts:12-51`).
pub const RTL_MAPPINGS: &[(&str, &str)] = &[
    ("-ml-", "-ms-"),
    ("-mr-", "-me-"),
    ("ml-", "ms-"),
    ("mr-", "me-"),
    ("pl-", "ps-"),
    ("pr-", "pe-"),
    ("-left-", "-start-"),
    ("-right-", "-end-"),
    ("left-", "start-"),
    ("right-", "end-"),
    ("inset-l-", "inset-inline-start-"),
    ("inset-r-", "inset-inline-end-"),
    ("rounded-tl-", "rounded-ss-"),
    ("rounded-tr-", "rounded-se-"),
    ("rounded-bl-", "rounded-es-"),
    ("rounded-br-", "rounded-ee-"),
    ("rounded-l-", "rounded-s-"),
    ("rounded-r-", "rounded-e-"),
    ("border-l-", "border-s-"),
    ("border-r-", "border-e-"),
    ("border-l", "border-s"),
    ("border-r", "border-e"),
    ("text-left", "text-start"),
    ("text-right", "text-end"),
    ("scroll-ml-", "scroll-ms-"),
    ("scroll-mr-", "scroll-me-"),
    ("scroll-pl-", "scroll-ps-"),
    ("scroll-pr-", "scroll-pe-"),
    ("float-left", "float-start"),
    ("float-right", "float-end"),
    ("clear-left", "clear-start"),
    ("clear-right", "clear-end"),
    ("origin-top-left", "origin-top-start"),
    ("origin-top-right", "origin-top-end"),
    ("origin-bottom-left", "origin-bottom-start"),
    ("origin-bottom-right", "origin-bottom-end"),
    ("origin-left", "origin-start"),
    ("origin-right", "origin-end"),
];

/// Translate-x mappings that append an `rtl:` counterpart instead of replacing.
pub const RTL_TRANSLATE_X_MAPPINGS: &[(&str, &str)] = &[
    ("-translate-x-", "translate-x-"),
    ("translate-x-", "-translate-x-"),
];

/// Spacing/divider mappings that append an `rtl:*-reverse` counterpart.
pub const RTL_REVERSE_MAPPINGS: &[(&str, &str)] = &[
    ("space-x-", "space-x-reverse"),
    ("divide-x-", "divide-x-reverse"),
];

/// Exact-match swap mappings that append an `rtl:` swapped counterpart.
pub const RTL_SWAP_MAPPINGS: &[(&str, &str)] = &[
    ("cursor-w-resize", "cursor-e-resize"),
    ("cursor-e-resize", "cursor-w-resize"),
];

/// Slide animation mappings inside logical side variants: `(variant_substr, physical, logical)`.
pub const RTL_LOGICAL_SIDE_SLIDE_MAPPINGS: &[(&str, &str, &str)] = &[
    (
        "data-[side=inline-start]",
        "slide-in-from-right",
        "slide-in-from-end",
    ),
    (
        "data-[side=inline-start]",
        "slide-out-to-right",
        "slide-out-to-end",
    ),
    (
        "data-[side=inline-end]",
        "slide-in-from-left",
        "slide-in-from-start",
    ),
    (
        "data-[side=inline-end]",
        "slide-out-to-left",
        "slide-out-to-start",
    ),
];

/// Marker class for icons that should flip horizontally in RTL mode.
pub const RTL_FLIP_MARKER: &str = "cn-rtl-flip";

/// Positioning prefixes skipped when the variant targets physical sides (`data-[side=left|right]`).
const POSITIONING_PREFIXES: &[&str] = &["-left-", "-right-", "left-", "right-"];

/// Applies all 38 RTL mappings, companion tables, and `cn-rtl-flip` to a Tailwind class string
/// while preserving `{expr}` format interpolations and whitespace structure.
pub fn apply_rtl_classes(classes: &str) -> String {
    apply_rtl_classes_with_prefix(classes, None)
}

/// Prefix-aware variant of [`apply_rtl_classes`] for Tailwind v4 projects with `tailwind.prefix`
/// (e.g. `tw` or `tw:`). Peels an optional leading `{prefix}:` before running guards and RTL rules,
/// and re-prepends `{prefix}:` to every emitted token.
pub fn apply_rtl_classes_with_prefix(classes: &str, tw_prefix: Option<&str>) -> String {
    if classes.is_empty() {
        return String::new();
    }

    let prefix = normalize_tw_prefix(tw_prefix);
    let segments = split_format_segments(classes);
    let mut out = String::with_capacity(classes.len() + 16);
    for seg in segments {
        match seg {
            FormatSegment::Interpolation(expr) => out.push_str(expr),
            FormatSegment::Static(static_part) => {
                out.push_str(&apply_rtl_static_segment(static_part, prefix));
            }
        }
    }
    out
}

/// Losslessly transforms class-context string literals in Rust/RSX source code for RTL support,
/// leaving non-class literals (`data_slot`, `role`, `id`, UI copy, attributes) untouched.
pub fn transform_rtl_source(source: &str) -> Result<String> {
    transform_rtl_source_with_prefix(source, None)
}

/// Prefix-aware variant of [`transform_rtl_source`] for projects configured with a Tailwind v4
/// prefix (`tailwind.prefix`).
pub fn transform_rtl_source_with_prefix(source: &str, tw_prefix: Option<&str>) -> Result<String> {
    let file =
        syn::parse_file(source).context("failed to parse Rust source for RTL transform")?;

    let prefix = normalize_tw_prefix(tw_prefix);
    let mut collector = LiteralCollector::default();
    collector.visit_file(&file);

    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    for ((start, end), (value, in_class_context)) in collector.literals {
        if !in_class_context {
            continue;
        }

        let range = start..end;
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

        let transformed = apply_rtl_classes_with_prefix(&value, prefix);
        if transformed == value {
            continue;
        }

        let orig_literal = &source[range.start..range.end];
        let replacement = encode_rust_string_literal(orig_literal, &transformed);
        edits.push((range, replacement));
    }

    apply_byte_edits(source, edits)
}

fn normalize_tw_prefix(tw_prefix: Option<&str>) -> Option<&str> {
    tw_prefix
        .map(|p| p.trim().trim_end_matches(':'))
        .filter(|p| !p.is_empty())
}

fn apply_rtl_static_segment(static_part: &str, tw_prefix: Option<&str>) -> String {
    let mut out = String::with_capacity(static_part.len() + 16);
    let bytes = static_part.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let ws_start = i;
        while i < bytes.len() {
            let ch = static_part[i..].chars().next().expect("valid char boundary");
            if ch.is_whitespace() {
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        if i > ws_start {
            out.push_str(&static_part[ws_start..i]);
        }

        let tok_start = i;
        while i < bytes.len() {
            let ch = static_part[i..].chars().next().expect("valid char boundary");
            if !ch.is_whitespace() {
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        if i > tok_start {
            let token = &static_part[tok_start..i];
            let mapped = transform_rtl_token_with_prefix(token, tw_prefix);
            for (idx, part) in mapped.iter().enumerate() {
                if idx > 0 {
                    out.push(' ');
                }
                out.push_str(part);
            }
        }
    }

    out
}

fn transform_rtl_token_with_prefix(token: &str, tw_prefix: Option<&str>) -> Vec<String> {
    let Some(prefix) = tw_prefix else {
        return transform_rtl_token(token);
    };

    let (had_prefix, inner) = match token
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix(':'))
    {
        Some(rest) => (true, rest),
        None => (false, token),
    };

    let mapped = transform_rtl_token(inner);
    let changed = mapped.len() != 1 || mapped[0] != inner;
    if !had_prefix && !changed {
        return vec![token.to_string()];
    }

    mapped
        .into_iter()
        .map(|part| format!("{prefix}:{part}"))
        .collect()
}

fn find_last_top_level_slash(token: &str) -> Option<usize> {
    let mut bracket_depth: usize = 0;
    let mut paren_depth: usize = 0;
    let mut last_slash: Option<usize> = None;

    for (idx, b) in token.bytes().enumerate() {
        match b {
            b'[' => bracket_depth += 1,
            b']' => bracket_depth = bracket_depth.saturating_sub(1),
            b'(' => paren_depth += 1,
            b')' => paren_depth = paren_depth.saturating_sub(1),
            b'/' if bracket_depth == 0 && paren_depth == 0 => {
                last_slash = Some(idx);
            }
            _ => {}
        }
    }

    last_slash
}

struct ParsedClass<'a> {
    variant: Option<&'a str>,
    leading_important: bool,
    value: &'a str,
    modifier: Option<&'a str>,
    trailing_important: bool,
}

fn split_class_name(token: &str) -> ParsedClass<'_> {
    let (variant, rest) = match find_last_top_level_colon(token) {
        Some(colon_idx) => (Some(&token[..colon_idx]), &token[colon_idx + 1..]),
        None => (None, token),
    };

    let (raw_value, raw_modifier) = match find_last_top_level_slash(rest) {
        Some(slash_idx) => (&rest[..slash_idx], Some(&rest[slash_idx + 1..])),
        None => (rest, None),
    };

    let (leading_important, value_after_lead) = match raw_value.strip_prefix('!') {
        Some(v) => (true, v),
        None => (false, raw_value),
    };

    let (value, modifier, trailing_important) = match raw_modifier {
        Some(m) => match m.strip_suffix('!') {
            Some(m_stripped) => (value_after_lead, Some(m_stripped), true),
            None => (value_after_lead, Some(m), false),
        },
        None => match value_after_lead.strip_suffix('!') {
            Some(v_stripped) => (v_stripped, None, true),
            None => (value_after_lead, None, false),
        },
    };

    ParsedClass {
        variant,
        leading_important,
        value,
        modifier,
        trailing_important,
    }
}

fn reassemble_class(
    rtl_prefix: bool,
    variant: Option<&str>,
    leading_important: bool,
    value: &str,
    modifier: Option<&str>,
    trailing_important: bool,
) -> String {
    let mut out = String::new();
    if rtl_prefix {
        out.push_str("rtl:");
    }
    if let Some(v) = variant {
        out.push_str(v);
        out.push(':');
    }
    if leading_important {
        out.push('!');
    }
    out.push_str(value);
    if let Some(m) = modifier {
        out.push('/');
        out.push_str(m);
    }
    if trailing_important {
        out.push('!');
    }
    out
}

fn transform_rtl_token(token: &str) -> Vec<String> {
    // Skip classes that already have an explicit rtl: or ltr: prefix.
    if token.starts_with("rtl:") || token.starts_with("ltr:") {
        return vec![token.to_string()];
    }

    // Replace the cn-rtl-flip marker with rtl:rotate-180.
    if token == RTL_FLIP_MARKER {
        return vec!["rtl:rotate-180".to_string()];
    }

    let parsed = split_class_name(token);
    if parsed.value.is_empty() {
        return vec![token.to_string()];
    }

    // 1. Translate-x patterns: append rtl: counterpart.
    for &(physical, rtl_physical) in RTL_TRANSLATE_X_MAPPINGS {
        if let Some(rest) = parsed.value.strip_prefix(physical) {
            let rtl_value = format!("{rtl_physical}{rest}");
            let rtl_class = reassemble_class(
                true,
                parsed.variant,
                parsed.leading_important,
                &rtl_value,
                parsed.modifier,
                parsed.trailing_important,
            );
            return vec![token.to_string(), rtl_class];
        }
    }

    // 2. space-x / divide-x patterns: append rtl:*-reverse counterpart.
    for &(prefix, reverse_class) in RTL_REVERSE_MAPPINGS {
        if parsed.value.starts_with(prefix) {
            let rtl_class = reassemble_class(
                true,
                parsed.variant,
                parsed.leading_important,
                reverse_class,
                None,
                parsed.trailing_important,
            );
            return vec![token.to_string(), rtl_class];
        }
    }

    // 3. Cursor swap patterns: exact match, append rtl: swapped counterpart.
    for &(physical, swapped) in RTL_SWAP_MAPPINGS {
        if parsed.value == physical {
            let rtl_class = reassemble_class(
                true,
                parsed.variant,
                parsed.leading_important,
                swapped,
                None,
                parsed.trailing_important,
            );
            return vec![token.to_string(), rtl_class];
        }
    }

    // 4. Slide animations inside logical side variants.
    for &(variant_pattern, physical, logical) in RTL_LOGICAL_SIDE_SLIDE_MAPPINGS {
        if parsed.variant.is_some_and(|v| v.contains(variant_pattern))
            && let Some(rest) = parsed.value.strip_prefix(physical) {
                let mapped_value = format!("{logical}{rest}");
                return vec![reassemble_class(
                    false,
                    parsed.variant,
                    parsed.leading_important,
                    &mapped_value,
                    parsed.modifier,
                    parsed.trailing_important,
                )];
            }
    }

    // 5. Direct physical-to-logical replacement across all 38 RTL_MAPPINGS.
    let is_physical_side_variant = parsed
        .variant
        .is_some_and(|v| v.contains("data-[side=left]") || v.contains("data-[side=right]"));

    for &(physical, logical) in RTL_MAPPINGS {
        if is_physical_side_variant
            && POSITIONING_PREFIXES
                .iter()
                .any(|p| physical.starts_with(p))
        {
            continue;
        }

        if let Some(rest) = parsed.value.strip_prefix(physical) {
            // Patterns without a trailing '-' require an exact match so e.g.
            // `border-ring` or `border-lime-500` are never corrupted by `border-r`/`border-l`.
            if !physical.ends_with('-') && !rest.is_empty() {
                continue;
            }
            let mapped_value = format!("{logical}{rest}");
            return vec![reassemble_class(
                false,
                parsed.variant,
                parsed.leading_important,
                &mapped_value,
                parsed.modifier,
                parsed.trailing_important,
            )];
        }
    }

    vec![token.to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_38_direct_rtl_mappings_transform_accurately() {
        assert_eq!(RTL_MAPPINGS.len(), 38);

        let cases = [
            ("-ml-4", "-ms-4"),
            ("-mr-2", "-me-2"),
            ("ml-4", "ms-4"),
            ("mr-2", "me-2"),
            ("pl-6", "ps-6"),
            ("pr-3", "pe-3"),
            ("-left-1", "-start-1"),
            ("-right-2", "-end-2"),
            ("left-0", "start-0"),
            ("right-4", "end-4"),
            ("inset-l-2", "inset-inline-start-2"),
            ("inset-r-4", "inset-inline-end-4"),
            ("rounded-tl-md", "rounded-ss-md"),
            ("rounded-tr-lg", "rounded-se-lg"),
            ("rounded-bl-sm", "rounded-es-sm"),
            ("rounded-br-xl", "rounded-ee-xl"),
            ("rounded-l-md", "rounded-s-md"),
            ("rounded-r-md", "rounded-e-md"),
            ("border-l-2", "border-s-2"),
            ("border-r-4", "border-e-4"),
            ("border-l", "border-s"),
            ("border-r", "border-e"),
            ("text-left", "text-start"),
            ("text-right", "text-end"),
            ("scroll-ml-4", "scroll-ms-4"),
            ("scroll-mr-4", "scroll-me-4"),
            ("scroll-pl-2", "scroll-ps-2"),
            ("scroll-pr-2", "scroll-pe-2"),
            ("float-left", "float-start"),
            ("float-right", "float-end"),
            ("clear-left", "clear-start"),
            ("clear-right", "clear-end"),
            ("origin-top-left", "origin-top-start"),
            ("origin-top-right", "origin-top-end"),
            ("origin-bottom-left", "origin-bottom-start"),
            ("origin-bottom-right", "origin-bottom-end"),
            ("origin-left", "origin-start"),
            ("origin-right", "origin-end"),
        ];

        assert_eq!(cases.len(), 38);
        for (input, expected) in cases {
            assert_eq!(
                apply_rtl_classes(input),
                expected,
                "failed for direct rule `{input}`"
            );
        }
    }

    #[test]
    fn companion_tables_and_flip_marker_transform_accurately() {
        // RTL_TRANSLATE_X_MAPPINGS
        assert_eq!(
            apply_rtl_classes("-translate-x-1/2"),
            "-translate-x-1/2 rtl:translate-x-1/2"
        );
        assert_eq!(
            apply_rtl_classes("translate-x-4"),
            "translate-x-4 rtl:-translate-x-4"
        );
        assert_eq!(
            apply_rtl_classes("md:hover:-translate-x-1/2!"),
            "md:hover:-translate-x-1/2! rtl:md:hover:translate-x-1/2!"
        );

        // RTL_REVERSE_MAPPINGS
        assert_eq!(
            apply_rtl_classes("space-x-2"),
            "space-x-2 rtl:space-x-reverse"
        );
        assert_eq!(
            apply_rtl_classes("sm:divide-x-4"),
            "sm:divide-x-4 rtl:sm:divide-x-reverse"
        );

        // RTL_SWAP_MAPPINGS
        assert_eq!(
            apply_rtl_classes("cursor-w-resize"),
            "cursor-w-resize rtl:cursor-e-resize"
        );
        assert_eq!(
            apply_rtl_classes("hover:cursor-e-resize"),
            "hover:cursor-e-resize rtl:hover:cursor-w-resize"
        );

        // RTL_LOGICAL_SIDE_SLIDE_MAPPINGS
        assert_eq!(
            apply_rtl_classes("data-[side=inline-start]:slide-in-from-right-2"),
            "data-[side=inline-start]:slide-in-from-end-2"
        );
        assert_eq!(
            apply_rtl_classes("data-[side=inline-start]:slide-out-to-right-2"),
            "data-[side=inline-start]:slide-out-to-end-2"
        );
        assert_eq!(
            apply_rtl_classes("data-[side=inline-end]:slide-in-from-left-2"),
            "data-[side=inline-end]:slide-in-from-start-2"
        );
        assert_eq!(
            apply_rtl_classes("data-[side=inline-end]:slide-out-to-left-2"),
            "data-[side=inline-end]:slide-out-to-start-2"
        );

        // cn-rtl-flip marker
        assert_eq!(apply_rtl_classes("size-4 cn-rtl-flip"), "size-4 rtl:rotate-180");
    }

    #[test]
    fn exclusions_important_modifiers_and_interpolations_are_preserved() {
        // Already prefixed with rtl: or ltr:
        assert_eq!(apply_rtl_classes("rtl:ml-4 ltr:mr-2"), "rtl:ml-4 ltr:mr-2");

        // Exact-match guard prevents corrupting border-ring or border-lime-500
        assert_eq!(
            apply_rtl_classes("border-ring border-lime-500 border-red-500 border-l"),
            "border-ring border-lime-500 border-red-500 border-s"
        );

        // Physical side variants skip positioning prefixes but still convert spacing/text
        assert_eq!(
            apply_rtl_classes(
                "data-[side=left]:left-2 data-[side=right]:-right-1 data-[side=left]:ml-2 data-[side=right]:text-right"
            ),
            "data-[side=left]:left-2 data-[side=right]:-right-1 data-[side=left]:ms-2 data-[side=right]:text-end"
        );

        // Leading and trailing important modifiers + opacity modifiers
        assert_eq!(
            apply_rtl_classes("!ml-2 mr-4! md:!border-l border-r-2/50! text-left!"),
            "!ms-2 me-4! md:!border-s border-e-2/50! text-start!"
        );

        // Format interpolation preservation
        assert_eq!(
            apply_rtl_classes("ml-2 {extra_classes} pr-4"),
            "ms-2 {extra_classes} pe-4"
        );
    }

    #[test]
    fn transform_rtl_source_scopes_to_class_contexts_and_produces_valid_rust() {
        let src = r#"
const PANEL_CLASS: &str = "pl-4 pr-2 border-l border-ring text-left";
const ROLE_NAME: &str = "text-left border-l";

pub fn demo(extra: &str) -> Element {
    let cls = cn(&["ml-2 space-x-2", extra]);
    rsx! {
        div {
            data_slot: "text-left",
            role: "ml-4",
            class: "mr-3 -translate-x-1/2 cn-rtl-flip {extra}",
            "Keep text-left UI copy untouched"
        }
    }
}
"#;

        let out = transform_rtl_source(src).expect("RTL source transform should succeed");
        syn::parse_file(&out).expect("RTL-transformed Rust must parse cleanly");

        assert!(out.contains(
            r#"const PANEL_CLASS: &str = "ps-4 pe-2 border-s border-ring text-start";"#
        ));
        assert!(out.contains(r#"let cls = cn(&["ms-2 space-x-2 rtl:space-x-reverse", extra]);"#));
        assert!(out.contains(
            r#"class: "me-3 -translate-x-1/2 rtl:translate-x-1/2 rtl:rotate-180 {extra}","#
        ));

        // Non-class literals remain untouched
        assert!(out.contains(r#"const ROLE_NAME: &str = "text-left border-l";"#));
        assert!(out.contains(r#"data_slot: "text-left","#));
        assert!(out.contains(r#"role: "ml-4","#));
        assert!(out.contains(r#""Keep text-left UI copy untouched""#));
    }

    #[test]
    fn apply_rtl_classes_with_prefix_handles_tailwind_v4_prefix() {
        assert_eq!(
            apply_rtl_classes_with_prefix("tw:space-x-2", Some("tw")),
            "tw:space-x-2 tw:rtl:space-x-reverse"
        );
        assert_eq!(
            apply_rtl_classes_with_prefix("tw:-translate-x-1/2", Some("tw:")),
            "tw:-translate-x-1/2 tw:rtl:translate-x-1/2"
        );
        assert_eq!(
            apply_rtl_classes_with_prefix("tw:rtl:ml-4", Some("tw")),
            "tw:rtl:ml-4"
        );
        assert_eq!(
            apply_rtl_classes_with_prefix("cn-rtl-flip", Some("tw")),
            "tw:rtl:rotate-180"
        );
        assert_eq!(
            apply_rtl_classes_with_prefix("tw:pl-4", Some("tw")),
            "tw:ps-4"
        );
        assert_eq!(
            apply_rtl_classes_with_prefix("group tw:cursor-w-resize tw:flex", Some("tw")),
            "group tw:cursor-w-resize tw:rtl:cursor-e-resize tw:flex"
        );
    }

    #[test]
    fn preserves_icons_rs_non_class_cn_rtl_flip_comparison_while_rewriting_class_attrs() {
        let src = r#"
fn render_icon(props_class: Option<&str>) -> Element {
    let has_flip = props_class
        .is_some_and(|c| c.split_whitespace().any(|t| t == "cn-rtl-flip"));
    let _ = has_flip;
    rsx! {
        svg {
            class: "cn-rtl-flip ml-2",
        }
    }
}
"#;

        let out = transform_rtl_source(src).expect("RTL transform should succeed");
        syn::parse_file(&out).expect("output must be valid Rust");
        assert!(
            out.contains(r#"t == "cn-rtl-flip""#),
            "non-class cn-rtl-flip comparison must be preserved untouched:\n{out}"
        );
        assert!(
            out.contains(r#"class: "rtl:rotate-180 ms-2","#),
            "class attribute must rewrite cn-rtl-flip and ml-2:\n{out}"
        );
    }
}
