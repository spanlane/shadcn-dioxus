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

    tw_merge::merge::merge_classes(&joined)
}

/// Ergonomic two-argument class merger for component wrappers combining a static
/// base class string with an optional caller override.
#[must_use]
pub fn cn2(base: &str, extra: Option<&str>) -> String {
    let base = base.trim();
    match extra.map(str::trim).filter(|s| !s.is_empty()) {
        Some(extra) if !base.is_empty() => tw_merge::merge::tw_merge_slice(&[base, extra]),
        Some(extra) => tw_merge::merge::merge_classes(extra),
        None if !base.is_empty() => tw_merge::merge::merge_classes(base),
        None => String::new(),
    }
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
