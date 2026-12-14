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

    let merged = merge_with_named_marker_shield(&joined);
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
        Some(extra) if !base.is_empty() => {
            if contains_named_marker(base) || contains_named_marker(extra) {
                let mut joined = String::with_capacity(base.len() + 1 + extra.len());
                joined.push_str(base);
                joined.push(' ');
                joined.push_str(extra);
                merge_with_named_marker_shield(&joined)
            } else {
                tw_merge::merge::tw_merge_slice(&[base, extra])
            }
        }
        Some(extra) => merge_with_named_marker_shield(extra),
        None => return base.to_owned(),
    };
    resolve_logical_collisions(&merged)
}

fn contains_named_marker(input: &str) -> bool {
    input.contains("group/") || input.contains("peer/") || input.contains("@container/")
}

fn is_named_marker_token(token: &str) -> bool {
    let (_, raw) = split_variant_and_utility(token);
    let core = raw.trim_start_matches('!').trim_end_matches('!');
    core.strip_prefix("group/")
        .or_else(|| core.strip_prefix("peer/"))
        .or_else(|| core.strip_prefix("@container/"))
        .is_some_and(|suffix| !suffix.is_empty())
}

/// Shields Tailwind v4 named markers (`group/<name>`, `peer/<name>`,
/// `@container/<name>`) from `tw_merge 0.1` collisions with unnamed `group` /
/// `peer` / `@container` tokens.
fn merge_with_named_marker_shield(input: &str) -> String {
    if !contains_named_marker(input) {
        return tw_merge::merge::merge_classes(input);
    }

    let tokens: Vec<&str> = input.split_whitespace().collect();
    let mut markers: Vec<(String, &str)> = Vec::new();
    let mut shielded_tokens: Vec<String> = Vec::with_capacity(tokens.len());
    let mut sentinel_id = 0usize;

    for (idx, &tok) in tokens.iter().enumerate() {
        if is_named_marker_token(tok) {
            if tokens[idx + 1..].contains(&tok) {
                continue;
            }
            // Avoid `__` in sentinels: `tw_merge 0.1.22` collides any class
            // containing `__` under the `custom-bem` collision group.
            let sentinel = loop {
                let candidate = format!("twm-marker-shield-{sentinel_id}");
                sentinel_id += 1;
                if !input.contains(&candidate) {
                    break candidate;
                }
            };
            shielded_tokens.push(sentinel.clone());
            markers.push((sentinel, tok));
        } else {
            shielded_tokens.push(tok.to_owned());
        }
    }

    if markers.is_empty() {
        return tw_merge::merge::merge_classes(input);
    }

    let shielded = shielded_tokens.join(" ");
    let merged = tw_merge::merge::merge_classes(&shielded);

    let restored: Vec<&str> = merged
        .split_whitespace()
        .map(|tok| {
            markers
                .iter()
                .find(|(sentinel, _)| sentinel == tok)
                .map_or(tok, |(_, orig)| *orig)
        })
        .collect();
    restored.join(" ")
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
        if let Some(key) = keys[idx]
            && keys[idx + 1..].contains(&Some(key)) {
                continue;
            }
        out.push(*tok);
    }
    out.join(" ")
}

fn split_variant_and_utility(token: &str) -> (&str, &str) {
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

    match last_colon {
        Some(idx) => (&token[..idx], &token[idx + 1..]),
        None => ("", token),
    }
}

fn logical_collision_key(token: &str) -> Option<(&str, &'static str)> {
    let (variant, raw) = split_variant_and_utility(token);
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

    #[test]
    fn shields_named_markers_from_tw_merge_collisions() {
        let nav = cn([
            "cn-navigation-menu-trigger group/navigation-menu-trigger",
            "group",
        ]);
        let nav_tokens: Vec<&str> = nav.split_whitespace().collect();
        assert!(
            nav_tokens.contains(&"group/navigation-menu-trigger"),
            "got: {nav}"
        );
        assert!(nav_tokens.contains(&"group"), "got: {nav}");

        let btn = cn2("group/button inline-flex", Some("group/toggle size-8"));
        let btn_tokens: Vec<&str> = btn.split_whitespace().collect();
        assert!(btn_tokens.contains(&"group/button"), "got: {btn}");
        assert!(btn_tokens.contains(&"group/toggle"), "got: {btn}");
        assert!(btn_tokens.contains(&"inline-flex"), "got: {btn}");
        assert!(btn_tokens.contains(&"size-8"), "got: {btn}");

        let dup = cn(["group/a px-2", "group/a px-4"]);
        assert_eq!(dup, "group/a px-4");

        let responsive = cn(["md:group/foo", "md:group"]);
        let responsive_tokens: Vec<&str> = responsive.split_whitespace().collect();
        assert!(responsive_tokens.contains(&"md:group/foo"), "got: {responsive}");
        assert!(responsive_tokens.contains(&"md:group"), "got: {responsive}");

        let peer = cn(["peer/menu-button", "peer"]);
        let peer_tokens: Vec<&str> = peer.split_whitespace().collect();
        assert!(peer_tokens.contains(&"peer/menu-button"), "got: {peer}");
        assert!(peer_tokens.contains(&"peer"), "got: {peer}");

        let container = cn(["@container/card-header", "@container"]);
        let container_tokens: Vec<&str> = container.split_whitespace().collect();
        assert!(
            container_tokens.contains(&"@container/card-header"),
            "got: {container}"
        );
        assert!(container_tokens.contains(&"@container"), "got: {container}");
    }
}
