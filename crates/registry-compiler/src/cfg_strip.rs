//! Span-accurate stripping of `#[cfg(test)]` items from Rust source files.

use std::ops::Range;

use anyhow::{Context, Result, bail};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

/// Returns `true` if `attrs` contains a `#[cfg(...)]` attribute that gates on `test`,
/// including `#[cfg(test)]`, `#[cfg(all(test, ...))]`, and `#[cfg(any(test, ...))]`
/// (with arbitrary nesting of `all`/`any`, while excluding `not(test)`).
pub fn has_cfg_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(is_cfg_test_attr)
}

fn is_cfg_test_attr(attr: &syn::Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    let Ok(meta) = attr.parse_args::<syn::Meta>() else {
        return false;
    };
    meta_requires_test(&meta)
}

fn meta_requires_test(meta: &syn::Meta) -> bool {
    match meta {
        syn::Meta::Path(path) => path.is_ident("test"),
        syn::Meta::List(list) if list.path.is_ident("all") || list.path.is_ident("any") => {
            let Ok(nested) = list.parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            ) else {
                return false;
            };
            nested.iter().any(meta_requires_test)
        }
        _ => false,
    }
}

/// Returns the outer attributes slice attached to a `syn::Item`.
pub(crate) fn item_attrs(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Const(i) => &i.attrs,
        syn::Item::Enum(i) => &i.attrs,
        syn::Item::ExternCrate(i) => &i.attrs,
        syn::Item::Fn(i) => &i.attrs,
        syn::Item::ForeignMod(i) => &i.attrs,
        syn::Item::Impl(i) => &i.attrs,
        syn::Item::Macro(i) => &i.attrs,
        syn::Item::Mod(i) => &i.attrs,
        syn::Item::Static(i) => &i.attrs,
        syn::Item::Struct(i) => &i.attrs,
        syn::Item::Trait(i) => &i.attrs,
        syn::Item::TraitAlias(i) => &i.attrs,
        syn::Item::Type(i) => &i.attrs,
        syn::Item::Union(i) => &i.attrs,
        syn::Item::Use(i) => &i.attrs,
        _ => &[],
    }
}

/// Returns the outer attributes slice attached to a `syn::ImplItem`.
pub(crate) fn impl_item_attrs(item: &syn::ImplItem) -> &[syn::Attribute] {
    match item {
        syn::ImplItem::Const(i) => &i.attrs,
        syn::ImplItem::Fn(i) => &i.attrs,
        syn::ImplItem::Type(i) => &i.attrs,
        syn::ImplItem::Macro(i) => &i.attrs,
        _ => &[],
    }
}

#[derive(Default)]
struct CfgTestItemCollector {
    ranges: Vec<Range<usize>>,
}

impl<'ast> Visit<'ast> for CfgTestItemCollector {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        if has_cfg_test_attr(item_attrs(item)) {
            self.ranges.push(item.span().byte_range());
            return;
        }
        visit::visit_item(self, item);
    }

    fn visit_impl_item(&mut self, item: &'ast syn::ImplItem) {
        if has_cfg_test_attr(impl_item_attrs(item)) {
            self.ranges.push(item.span().byte_range());
            return;
        }
        visit::visit_impl_item(self, item);
    }
}

/// Span-accurately strips every `syn::Item` (and `syn::ImplItem`) carrying `#[cfg(test)]`,
/// `#[cfg(all(test, ...))]`, or `#[cfg(any(test, ...))]` from `source`.
///
/// Preserves all formatting, comments, and whitespace of non-test code, and trims
/// redundant trailing blank lines left behind by stripped items.
pub fn strip_cfg_test_items(source: &str) -> Result<String> {
    let file = syn::parse_file(source).context("failed to parse Rust source with syn")?;

    let mut collector = CfgTestItemCollector::default();
    collector.visit_file(&file);

    if collector.ranges.is_empty() {
        return Ok(source.to_string());
    }

    let mut ranges = collector.ranges;
    ranges.sort_by(|a, b| b.start.cmp(&a.start).then_with(|| b.end.cmp(&a.end)));
    ranges.dedup();

    let mut prev_start = source.len();
    for range in &ranges {
        if range.start > range.end
            || range.end > source.len()
            || !source.is_char_boundary(range.start)
            || !source.is_char_boundary(range.end)
        {
            bail!(
                "invalid cfg(test) byte range {:?} for source of length {}",
                range,
                source.len()
            );
        }
        if range.end > prev_start {
            bail!(
                "overlapping cfg(test) byte range {:?} conflicts with subsequent start {}",
                range,
                prev_start
            );
        }
        prev_start = range.start;
    }

    let mut out = source.to_string();
    for range in ranges {
        let (start, end) = expand_removal_range(&out, range);
        out.replace_range(start..end, "");
    }

    let trimmed = out.trim_end();
    if trimmed.is_empty() {
        Ok(String::new())
    } else if source.ends_with('\n') {
        Ok(format!("{trimmed}\n"))
    } else {
        Ok(trimmed.to_string())
    }
}

/// Expands a removed item's byte range to clean up its own line indentation, trailing newline,
/// and any redundant double blank line left in the middle of a file.
fn expand_removal_range(s: &str, range: Range<usize>) -> (usize, usize) {
    let bytes = s.as_bytes();
    let mut start = range.start;
    let mut end = range.end;

    // Extend `start` backward across horizontal whitespace if this item starts its line.
    let line_start = match s[..start].rfind('\n') {
        Some(nl) => nl + 1,
        None => 0,
    };
    let starts_own_line = bytes[line_start..start]
        .iter()
        .all(|&b| b == b' ' || b == b'\t');
    if starts_own_line {
        start = line_start;
    }

    // Extend `end` forward across trailing horizontal whitespace and one newline if the item
    // occupies the rest of its ending line.
    if starts_own_line {
        let mut cursor = end;
        while cursor < bytes.len() && (bytes[cursor] == b' ' || bytes[cursor] == b'\t') {
            cursor += 1;
        }
        if cursor < bytes.len() && bytes[cursor] == b'\r' {
            cursor += 1;
        }
        if cursor < bytes.len() && bytes[cursor] == b'\n' {
            end = cursor + 1;
        } else if cursor == bytes.len() {
            end = cursor;
        }

        // If the removal sits between two blank lines, absorb one trailing blank line so
        // surrounding non-test items retain a single blank line separator.
        let preceded_by_blank =
            s[..start].ends_with("\n\n") || s[..start].ends_with("\r\n\r\n");
        if preceded_by_blank {
            if s[end..].starts_with("\r\n") {
                end += 2;
            } else if s[end..].starts_with('\n') {
                end += 1;
            }
        }
    }

    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_cfg_test_and_cfg_all_test_while_preserving_comments_and_not_test() {
        let src = r#"//! Module doc preserved.

// Leading comment preserved.
pub fn alpha() -> i32 {
    1
}

#[cfg(not(test))]
pub fn prod_only() -> i32 {
    2
}

#[cfg(all(test, feature = "forms"))]
fn test_helper() {}

/// Middle doc comment preserved.
pub fn beta() -> i32 {
    3
}

#[cfg(any(test, feature = "bench-tests"))]
fn any_test_helper() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        assert_eq!(alpha(), 1);
    }
}
"#;

        let stripped = strip_cfg_test_items(src).expect("strip cfg(test) items");
        assert!(stripped.contains("//! Module doc preserved."));
        assert!(stripped.contains("// Leading comment preserved."));
        assert!(stripped.contains("pub fn alpha()"));
        assert!(stripped.contains("#[cfg(not(test))]\npub fn prod_only()"));
        assert!(stripped.contains("/// Middle doc comment preserved."));
        assert!(stripped.contains("pub fn beta()"));
        assert!(!stripped.contains("test_helper"));
        assert!(!stripped.contains("any_test_helper"));
        assert!(!stripped.contains("mod tests"));
        assert!(!stripped.contains("#[cfg(test)]"));
        assert!(!stripped.contains("\n\n\n"), "should not leave triple newlines:\n{stripped}");
        assert!(stripped.ends_with("}\n"));
    }

    #[test]
    fn returns_source_unchanged_when_no_cfg_test_items_exist() {
        let src = "pub fn pure() -> usize { 42 }\n";
        let out = strip_cfg_test_items(src).expect("strip no-op");
        assert_eq!(out, src);
    }
}
