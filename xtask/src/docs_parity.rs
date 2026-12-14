use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

/// Local-only component pages intentionally extending upstream `shadcn-ui/base`.
const ALLOW_LOCAL_ONLY_PAGES: &[&str] = &[
    "date-field",
    "date-range-field",
    "meter",
    "range-calendar",
    "rating-group",
    "sonner",
    "time-field",
    "time-range-field",
    "toolbar",
];

/// Upstream `base/*.mdx` pages deferred to future implementation waves.
const ALLOW_REFERENCE_ONLY_PAGES: &[&str] = &["code-block", "trace"];

/// Declarative allowlist entry for a shared component page with tracked
/// intentional or deferred preview divergences.
#[derive(Debug, Clone, Copy)]
pub struct PageAllowlist {
    pub page: &'static str,
    /// Local preview names intentionally present without an upstream counterpart.
    pub allowed_extra: &'static [&'static str],
    /// Upstream preview names deferred / not yet ported locally.
    pub allowed_missing: &'static [&'static str],
    /// `(local_name, ref_name)` pairs representing renamed equivalents.
    pub renamed_pairs: &'static [(&'static str, &'static str)],
    /// Whether the hero (first) preview is intentionally different from upstream.
    pub allow_hero_override: bool,
}

/// Tracked intentional/deferred divergences for shared pages.
///
/// Pages NOT listed here (including `chart`, `toast`, and the 36 identical
/// upstream pages) are strictly enforced 1:1 with zero drift.
const PAGE_ALLOWLIST: &[PageAllowlist] = &[
    PageAllowlist {
        page: "button",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[("button-as-child", "button-render")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "calendar",
        allowed_extra: &[],
        allowed_missing: &["calendar-hijri", "calendar-week-numbers"],
        renamed_pairs: &[
            ("calendar-dropdown", "calendar-caption"),
            ("calendar-date-time", "calendar-time"),
            ("calendar-custom-cell-size", "calendar-custom-days"),
        ],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "card",
        allowed_extra: &[],
        allowed_missing: &["card-spacing", "card-edge-to-edge"],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "carousel",
        allowed_extra: &[],
        allowed_missing: &["carousel-plugin"],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "checkbox",
        allowed_extra: &["checkbox-indeterminate"],
        allowed_missing: &[],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "combobox",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[("combobox-custom-items", "combobox-custom")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "command",
        allowed_extra: &["command-dialog"],
        allowed_missing: &[],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "dialog",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[("dialog-custom-close-button", "dialog-close-button")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "direction",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[("direction-demo", "card-rtl")],
        allow_hero_override: true,
    },
    PageAllowlist {
        page: "drawer",
        allowed_extra: &[
            "drawer-detached-handle",
            "drawer-swipe-area",
            "drawer-scrollable-content",
            "drawer-rtl",
        ],
        allowed_missing: &[],
        renamed_pairs: &[("drawer-responsive-dialog", "drawer-dialog")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "input-group",
        allowed_extra: &[
            "input-group-tooltip",
            "input-group-label",
            "input-group-button-group",
        ],
        allowed_missing: &[],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "label",
        allowed_extra: &["label-disabled"],
        allowed_missing: &[],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "marker",
        allowed_extra: &["marker-group"],
        allowed_missing: &[],
        renamed_pairs: &[("marker-button", "marker-link-button")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "message",
        allowed_extra: &["message-variants", "message-streaming", "message-thread"],
        allowed_missing: &[],
        renamed_pairs: &[("message-attachments", "message-attachment")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "message-scroller",
        allowed_extra: &["message-scroller-auto-scroll", "message-scroller-scroll-button"],
        allowed_missing: &[
            "message-scroller-group-chat",
            "message-scroller-previous-context",
            "message-scroller-animation",
            "message-scroller-visibility",
            "message-scroller-scrollable",
        ],
        renamed_pairs: &[("message-scroller-default-position", "message-scroller-opening-position")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "native-select",
        allowed_extra: &["native-select-sizes"],
        allowed_missing: &[],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "navigation-menu",
        allowed_extra: &["navigation-menu-simple"],
        allowed_missing: &[],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "pagination",
        allowed_extra: &["pagination-stateful"],
        allowed_missing: &[],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "popover",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[("popover-align", "popover-alignments")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "scroll-area",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[("scroll-area-horizontal", "scroll-area-horizontal-demo")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "sidebar",
        allowed_extra: &["sidebar-07"],
        allowed_missing: &[],
        renamed_pairs: &[],
        allow_hero_override: true,
    },
    PageAllowlist {
        page: "spinner",
        allowed_extra: &["spinner-color", "spinner-item"],
        allowed_missing: &["spinner-custom"],
        renamed_pairs: &[],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "switch",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[("switch-size", "switch-sizes")],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "toggle",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[
            ("toggle-with-text", "toggle-text"),
            ("toggle-size", "toggle-sizes"),
        ],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "toggle-group",
        allowed_extra: &["toggle-group-single"],
        allowed_missing: &[],
        renamed_pairs: &[
            ("toggle-group-size", "toggle-group-sizes"),
            ("toggle-group-custom", "toggle-group-font-weight-selector"),
        ],
        allow_hero_override: false,
    },
    PageAllowlist {
        page: "tooltip",
        allowed_extra: &[],
        allowed_missing: &[],
        renamed_pairs: &[("tooltip-kbd", "tooltip-keyboard")],
        allow_hero_override: false,
    },
];

/// Extracts `<ComponentPreview ... name="..." ... />` preview names in document
/// order, respecting quoted attribute values (including `>` inside Tailwind
/// arbitrary selectors) and skipping fenced code blocks.
pub fn extract_component_previews(markdown: &str) -> Vec<String> {
    let mut stripped = String::with_capacity(markdown.len());
    let mut in_fence = false;
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            stripped.push('\n');
            continue;
        }
        if !in_fence {
            stripped.push_str(line);
        }
        stripped.push('\n');
    }

    let bytes = stripped.as_bytes();
    let needle = b"<ComponentPreview";
    let mut previews = Vec::new();
    let mut pos = 0usize;

    while pos + needle.len() <= bytes.len() {
        let Some(rel) = stripped[pos..].find("<ComponentPreview") else {
            break;
        };
        let tag_start = pos + rel;
        let after_name = tag_start + needle.len();
        if after_name < bytes.len()
            && !bytes[after_name].is_ascii_whitespace()
            && bytes[after_name] != b'/'
            && bytes[after_name] != b'>'
        {
            pos = after_name;
            continue;
        }

        let mut i = after_name;
        let mut quote: Option<u8> = None;
        while i < bytes.len() {
            let b = bytes[i];
            match quote {
                Some(q) => {
                    if b == b'\\' && i + 1 < bytes.len() {
                        i += 2;
                        continue;
                    }
                    if b == q {
                        quote = None;
                    }
                }
                None => {
                    if b == b'"' || b == b'\'' {
                        quote = Some(b);
                    } else if b == b'>' {
                        break;
                    }
                }
            }
            i += 1;
        }

        if i >= bytes.len() {
            break;
        }

        let tag_body = &stripped[after_name..i];
        if let Some(name) = extract_name_attr(tag_body) {
            previews.push(name);
        }
        pos = i + 1;
    }

    previews
}

fn extract_name_attr(tag_body: &str) -> Option<String> {
    let bytes = tag_body.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'/' {
            break;
        }

        let key_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let key = &tag_body[key_start..i];

        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }

        let value = if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            i += 1;
            let val_start = i;
            while i < bytes.len() && bytes[i] != q {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                i += 1;
            }
            let val = &tag_body[val_start..i.min(bytes.len())];
            if i < bytes.len() {
                i += 1;
            }
            val
        } else if bytes[i] == b'{' {
            let mut depth = 1usize;
            i += 1;
            let val_start = i;
            while i < bytes.len() && depth > 0 {
                match bytes[i] {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => {}
                }
                i += 1;
            }
            &tag_body[val_start..i.saturating_sub(1)]
        } else {
            let val_start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'/' {
                i += 1;
            }
            &tag_body[val_start..i]
        };

        if key == "name" {
            return Some(value.to_owned());
        }
    }

    None
}

#[derive(Debug, Default)]
pub struct AuditSummary {
    pub shared_pages: usize,
    pub strict_identical_pages: usize,
    pub allowlisted_pages: usize,
    pub local_only_pages: usize,
    pub reference_only_pages: usize,
    pub violations: Vec<String>,
}

fn load_previews_dir(dir: &Path, ext: &str) -> Result<BTreeMap<String, Vec<String>>> {
    let mut map = BTreeMap::new();
    let entries = fs::read_dir(dir)
        .with_context(|| format!("failed to read docs directory {}", dir.display()))?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some(ext) {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let content = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        map.insert(stem.to_owned(), extract_component_previews(&content));
    }
    Ok(map)
}

/// Compares parsed local and upstream preview maps against the declarative
/// parity policy and returns an [`AuditSummary`].
pub fn audit_preview_maps(
    local: &BTreeMap<String, Vec<String>>,
    reference: &BTreeMap<String, Vec<String>>,
    allow_local_only: &[&str],
    allow_ref_only: &[&str],
    page_allowlist: &[PageAllowlist],
) -> AuditSummary {
    let mut summary = AuditSummary::default();
    let local_only_set: BTreeSet<&str> = allow_local_only.iter().copied().collect();
    let ref_only_set: BTreeSet<&str> = allow_ref_only.iter().copied().collect();
    let allowlist_map: BTreeMap<&str, PageAllowlist> =
        page_allowlist.iter().map(|entry| (entry.page, *entry)).collect();

    for page in local.keys() {
        if !reference.contains_key(page) {
            summary.local_only_pages += 1;
            if !local_only_set.contains(page.as_str()) {
                summary.violations.push(format!(
                    "[{page}] unlisted local-only component doc page (not in upstream base/)"
                ));
            }
        }
    }

    for page in reference.keys() {
        if !local.contains_key(page) {
            summary.reference_only_pages += 1;
            if !ref_only_set.contains(page.as_str()) {
                summary.violations.push(format!(
                    "[{page}] unlisted missing upstream base/{page}.mdx page"
                ));
            }
        }
    }

    for (page, local_previews) in local {
        let Some(ref_previews) = reference.get(page) else {
            continue;
        };
        summary.shared_pages += 1;

        if let Some(entry) = allowlist_map.get(page.as_str()) {
            summary.allowlisted_pages += 1;
            audit_allowlisted_page(page, local_previews, ref_previews, entry, &mut summary.violations);
        } else if local_previews == ref_previews {
            summary.strict_identical_pages += 1;
        } else {
            audit_strict_page(page, local_previews, ref_previews, &mut summary.violations);
        }
    }

    summary
}

fn audit_strict_page(
    page: &str,
    local: &[String],
    reference: &[String],
    violations: &mut Vec<String>,
) {
    if local.first() != reference.first() {
        violations.push(format!(
            "[{page}] hero preview mismatch: local={:?}, upstream={:?}",
            local.first(),
            reference.first()
        ));
    }

    let local_set: BTreeSet<&str> = local.iter().map(String::as_str).collect();
    let ref_set: BTreeSet<&str> = reference.iter().map(String::as_str).collect();

    let extras: Vec<&str> = local_set.difference(&ref_set).copied().collect();
    let missing: Vec<&str> = ref_set.difference(&local_set).copied().collect();

    if !extras.is_empty() {
        violations.push(format!("[{page}] unlisted extra preview(s): {extras:?}"));
    }
    if !missing.is_empty() {
        violations.push(format!("[{page}] unlisted missing preview(s): {missing:?}"));
    }
    if extras.is_empty() && missing.is_empty() && local != reference {
        violations.push(format!(
            "[{page}] preview order mismatch: local={local:?}, upstream={reference:?}"
        ));
    }
}

fn audit_allowlisted_page(
    page: &str,
    local: &[String],
    reference: &[String],
    entry: &PageAllowlist,
    violations: &mut Vec<String>,
) {
    let rename_local_to_ref: BTreeMap<&str, &str> = entry.renamed_pairs.iter().copied().collect();
    let rename_ref_to_local: BTreeMap<&str, &str> =
        entry.renamed_pairs.iter().map(|(l, r)| (*r, *l)).collect();
    let allowed_extra: BTreeSet<&str> = entry.allowed_extra.iter().copied().collect();
    let allowed_missing: BTreeSet<&str> = entry.allowed_missing.iter().copied().collect();

    if !entry.allow_hero_override {
        let mapped_local_hero = local
            .first()
            .map(|h| rename_local_to_ref.get(h.as_str()).copied().unwrap_or(h.as_str()));
        let ref_hero = reference.first().map(String::as_str);
        if mapped_local_hero != ref_hero {
            violations.push(format!(
                "[{page}] hero preview mismatch: local={:?} (mapped={:?}), upstream={:?}",
                local.first(),
                mapped_local_hero,
                ref_hero
            ));
        }
    }

    let ref_set: BTreeSet<&str> = reference.iter().map(String::as_str).collect();
    let local_set: BTreeSet<&str> = local.iter().map(String::as_str).collect();

    let mut unlisted_extra = Vec::new();
    for item in local {
        let s = item.as_str();
        let canonical = rename_local_to_ref.get(s).copied().unwrap_or(s);
        if !ref_set.contains(canonical) && !allowed_extra.contains(s) {
            unlisted_extra.push(s);
        }
    }

    let mut unlisted_missing = Vec::new();
    for item in reference {
        let s = item.as_str();
        let local_equiv = rename_ref_to_local.get(s).copied().unwrap_or(s);
        if !local_set.contains(local_equiv) && !allowed_missing.contains(s) {
            unlisted_missing.push(s);
        }
    }

    if !unlisted_extra.is_empty() {
        violations.push(format!(
            "[{page}] unlisted extra preview(s): {unlisted_extra:?}"
        ));
    }
    if !unlisted_missing.is_empty() {
        violations.push(format!(
            "[{page}] unlisted missing preview(s): {unlisted_missing:?}"
        ));
    }
}

pub fn run_audit_docs_parity(site_docs_dir: &Path, reference_docs_dir: &Path) -> Result<AuditSummary> {
    let local = load_previews_dir(site_docs_dir, "md")?;
    let reference = load_previews_dir(reference_docs_dir, "mdx")?;
    let summary = audit_preview_maps(
        &local,
        &reference,
        ALLOW_LOCAL_ONLY_PAGES,
        ALLOW_REFERENCE_ONLY_PAGES,
        PAGE_ALLOWLIST,
    );

    if !summary.violations.is_empty() {
        let mut msg = format!(
            "docs parity audit failed with {} violation(s):\n",
            summary.violations.len()
        );
        for v in &summary.violations {
            msg.push_str("  - ");
            msg.push_str(v);
            msg.push('\n');
        }
        bail!(msg);
    }

    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiline_component_previews_with_gt_inside_quotes() {
        let md = r#"
<ComponentPreview
  styleName="base-nova"
  name="chart-demo"
  className="theme-blue [&_.preview>div]:w-full [&_.preview>div]:border-none"
  hideCode
/>

```tsx
<ComponentPreview name="ignored-in-code-fence" />
```

<ComponentPreview name="chart-example" previewClassName="h-80" />
"#;
        assert_eq!(
            extract_component_previews(md),
            vec!["chart-demo".to_owned(), "chart-example".to_owned()]
        );
    }

    #[test]
    fn detects_hero_mismatch() {
        let mut local = BTreeMap::new();
        local.insert(
            "toast".to_owned(),
            vec!["toast-types".to_owned(), "toast-demo".to_owned()],
        );
        let mut reference = BTreeMap::new();
        reference.insert(
            "toast".to_owned(),
            vec!["toast-demo".to_owned(), "toast-types".to_owned()],
        );

        let summary = audit_preview_maps(&local, &reference, &[], &[], &[]);
        assert!(
            summary
                .violations
                .iter()
                .any(|v| v.contains("[toast] hero preview mismatch")),
            "expected hero mismatch, got: {:?}",
            summary.violations
        );
    }

    #[test]
    fn detects_unlisted_extra_preview() {
        let mut local = BTreeMap::new();
        local.insert(
            "toast".to_owned(),
            vec![
                "toast-demo".to_owned(),
                "toast-types".to_owned(),
                "toast-rogue".to_owned(),
            ],
        );
        let mut reference = BTreeMap::new();
        reference.insert(
            "toast".to_owned(),
            vec!["toast-demo".to_owned(), "toast-types".to_owned()],
        );

        let summary = audit_preview_maps(&local, &reference, &[], &[], &[]);
        assert!(
            summary
                .violations
                .iter()
                .any(|v| v.contains("unlisted extra") && v.contains("toast-rogue")),
            "expected unlisted extra, got: {:?}",
            summary.violations
        );
    }

    #[test]
    fn detects_unlisted_missing_preview() {
        let mut local = BTreeMap::new();
        local.insert("chart".to_owned(), vec!["chart-demo".to_owned()]);
        let mut reference = BTreeMap::new();
        reference.insert(
            "chart".to_owned(),
            vec!["chart-demo".to_owned(), "chart-rtl".to_owned()],
        );

        let summary = audit_preview_maps(&local, &reference, &[], &[], &[]);
        assert!(
            summary
                .violations
                .iter()
                .any(|v| v.contains("unlisted missing") && v.contains("chart-rtl")),
            "expected unlisted missing, got: {:?}",
            summary.violations
        );
    }

    #[test]
    fn passes_when_allowlisted_divergence_matches() {
        let mut local = BTreeMap::new();
        local.insert(
            "button".to_owned(),
            vec!["button-demo".to_owned(), "button-as-child".to_owned()],
        );
        local.insert(
            "navigation-menu".to_owned(),
            vec![
                "navigation-menu-demo".to_owned(),
                "navigation-menu-simple".to_owned(),
                "navigation-menu-rtl".to_owned(),
            ],
        );

        let mut reference = BTreeMap::new();
        reference.insert(
            "button".to_owned(),
            vec!["button-demo".to_owned(), "button-render".to_owned()],
        );
        reference.insert(
            "navigation-menu".to_owned(),
            vec![
                "navigation-menu-demo".to_owned(),
                "navigation-menu-rtl".to_owned(),
            ],
        );

        let summary = audit_preview_maps(&local, &reference, &[], &[], PAGE_ALLOWLIST);
        assert!(
            summary.violations.is_empty(),
            "expected zero violations, got: {:?}",
            summary.violations
        );
        assert_eq!(summary.allowlisted_pages, 2);
    }
}
