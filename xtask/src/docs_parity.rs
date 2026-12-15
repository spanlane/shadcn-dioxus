use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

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

/// Category 2 pages that carry `links.api: monoxus:...` for top header badges
/// while intentionally retaining a concise shadcn-owned `## API Reference` table.
const CAT2_MANUAL_API_PAGES: &[&str] = &[
    "alert-dialog",
    "aspect-ratio",
    "avatar",
    "button",
    "field",
];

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

/// Tracked intentional/deferred preview divergences for shared pages.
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
        allowed_extra: &["sidebar-demo"],
        allowed_missing: &[],
        renamed_pairs: &[("sidebar-07", "sidebar-demo")],
        allow_hero_override: false,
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

// ---------------------------------------------------------------------------
// Axis 1: Declarative H2/H3 Heading Parity Allowlist
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct HeadingAllowlist {
    pub page: &'static str,
    pub allowed_extra_h2: &'static [&'static str],
    pub allowed_missing_h2: &'static [&'static str],
    pub renamed_h2: &'static [(&'static str, &'static str)],
    pub allow_h2_order_override: bool,
    pub allow_h3_override: bool,
}

const HEADING_ALLOWLIST: &[HeadingAllowlist] = &[
    HeadingAllowlist {
        page: "button",
        allowed_extra_h2: &[],
        allowed_missing_h2: &[],
        renamed_h2: &[("As Child", "As Link")],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "calendar",
        allowed_extra_h2: &[],
        allowed_missing_h2: &[
            "About",
            "Persian / Hijri / Jalali Calendar",
            "Selected Date (With TimeZone)",
            "Week Numbers",
            "Changelog",
        ],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "card",
        allowed_extra_h2: &[],
        allowed_missing_h2: &["Spacing", "Changelog"],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "carousel",
        allowed_extra_h2: &[],
        allowed_missing_h2: &["About", "Events", "Plugins"],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "chart",
        allowed_extra_h2: &[],
        allowed_missing_h2: &["Updating to Recharts v3"],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "checkbox",
        allowed_extra_h2: &["Indeterminate"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        // Upstream puts `Invalid State` as a prose note before `Basic`; local places it on the `checkbox-invalid` preview.
        allow_h2_order_override: true,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "combobox",
        allowed_extra_h2: &[],
        allowed_missing_h2: &["Multiple Selection"],
        renamed_h2: &[],
        // Upstream has duplicate `Custom Items` H2 before `Basic` (upstream typo).
        allow_h2_order_override: true,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "command",
        allowed_extra_h2: &["Dialog"],
        allowed_missing_h2: &["About"],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "data-table",
        allowed_extra_h2: &["Usage", "Column Visibility", "Composable Subcomponents"],
        allowed_missing_h2: &[
            "Introduction",
            "Table of Contents",
            "Prerequisites",
            "Project Structure",
            "Set up Table Features",
            "Visibility",
            "Reusable Components",
        ],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: true,
    },
    HeadingAllowlist {
        page: "date-picker",
        allowed_extra_h2: &[],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        // Local `## Usage` splits into `### Single Date Picker` / `### Date Range Picker`.
        allow_h3_override: true,
    },
    HeadingAllowlist {
        page: "direction",
        allowed_extra_h2: &["RTL Configuration"],
        allowed_missing_h2: &[],
        renamed_h2: &[("use_direction", "useDirection")],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "drawer",
        allowed_extra_h2: &[
            "Detached Handle",
            "Swipe Area",
            "Scrollable Content",
            "Sides",
            "Responsive Dialog",
            "RTL",
        ],
        allowed_missing_h2: &[
            "Custom Sizes",
            "Styling",
            "Position",
            "Responsive",
            "Migrating from Vaul",
        ],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "input-group",
        allowed_extra_h2: &["Tooltip", "Label", "Button Group"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "label",
        allowed_extra_h2: &["Disabled"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "marker",
        allowed_extra_h2: &["Activity Group"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "message",
        allowed_extra_h2: &["Variants", "Streaming", "Thread"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "message-scroller",
        allowed_extra_h2: &[],
        allowed_missing_h2: &["MessageScroller", "Virtualization", "Unstyled"],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: true,
    },
    HeadingAllowlist {
        page: "native-select",
        allowed_extra_h2: &["Sizes"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "navigation-menu",
        allowed_extra_h2: &["Simple"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "pagination",
        allowed_extra_h2: &["Stateful Pagination"],
        allowed_missing_h2: &["Changelog"],
        renamed_h2: &[("Dioxus Router", "Next.js")],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "questionnaire",
        allowed_extra_h2: &[],
        allowed_missing_h2: &["Unstyled"],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "resizable",
        allowed_extra_h2: &[],
        allowed_missing_h2: &["Changelog"],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "sidebar",
        allowed_extra_h2: &[
            "Interactive Demo",
            "SidebarGroupLabel",
            "SidebarGroupAction",
            "SidebarGroupContent",
            "SidebarMenuItem",
            "SidebarSeparator",
            "Controlled",
        ],
        allowed_missing_h2: &["Controlled Sidebar", "Styling", "Changelog"],
        renamed_h2: &[("use_sidebar", "useSidebar")],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "spinner",
        allowed_extra_h2: &["Color", "Item"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "toast",
        allowed_extra_h2: &["Composition"],
        allowed_missing_h2: &[],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
    HeadingAllowlist {
        page: "toggle-group",
        allowed_extra_h2: &["Single"],
        allowed_missing_h2: &["Changelog"],
        renamed_h2: &[],
        allow_h2_order_override: false,
        allow_h3_override: false,
    },
];

// ---------------------------------------------------------------------------
// Axis 2: Preview Attribute Allowlist
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct PreviewAttrAllowlist {
    pub page: &'static str,
    pub preview_name: &'static str,
    pub attr: &'static str,
}

/// Minimal allowlist for intentional `<ComponentPreview>` attribute differences.
const PREVIEW_ATTR_ALLOWLIST: &[PreviewAttrAllowlist] = &[
    // Local workaround so non-portaled/anchored dropdown is not clipped by ComponentPreview's overflow-hidden.
    PreviewAttrAllowlist {
        page: "navigation-menu",
        preview_name: "navigation-menu-demo",
        attr: "className",
    },
    PreviewAttrAllowlist {
        page: "navigation-menu",
        preview_name: "navigation-menu-rtl",
        attr: "className",
    },
    // Intentional hero override (`allow_hero_override: true`): interactive LTR/RTL toggle vs upstream static `card-rtl`.
    PreviewAttrAllowlist {
        page: "direction",
        preview_name: "direction-demo",
        attr: "previewClassName",
    },
    PreviewAttrAllowlist {
        page: "direction",
        preview_name: "direction-demo",
        attr: "direction",
    },
    PreviewAttrAllowlist {
        page: "direction",
        preview_name: "direction-demo",
        attr: "hideCode",
    },
];

// ---------------------------------------------------------------------------
// Axis 4: Demo Layout/Size Class Allowlist (intentional Dioxus architecture diffs)
// ---------------------------------------------------------------------------

/// Demos with intentional structural/layout differences from React upstream
/// (e.g. `DatePicker::Root` internalizing `Popover::Content`, pure-Rust `DataTable`,
/// inline `sidebar-demo`, or Dioxus `MessageScroller` / `Chart` composition).
const DEMO_CLASS_ALLOWLIST: &[&str] = &[
    "bubble-variants",
    "chart-rtl",
    "chart-tooltip",
    "command-demo",
    "command-dialog",
    "data-table-demo",
    "data-table-rtl",
    "date-picker-basic",
    "date-picker-demo",
    "date-picker-dob",
    "date-picker-range",
    "date-picker-rtl",
    "date-picker-time",
    "drawer-sides",
    "dropdown-menu-rtl",
    "hover-card-rtl",
    "input-badge",
    "input-button-group",
    "input-grid",
    "item-image",
    "message-scroller-anchoring",
    "message-scroller-commands",
    "message-scroller-load-history",
    "message-scroller-streaming",
    "popover-basic",
    "popover-rtl",
    "sidebar-demo",
    "tooltip-rtl",
];

// ---------------------------------------------------------------------------
// Axis 2: `<ComponentPreview>` Full Spec Extraction
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewSpec {
    pub name: String,
    pub preview_class_name: Option<String>,
    pub class_name: Option<String>,
    pub align: String,
    pub direction: String,
    pub hide_code: bool,
    pub chrome_less_on_mobile: bool,
    pub preview_type: String,
}

#[cfg(test)]
impl PreviewSpec {
    pub fn simple(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            preview_class_name: None,
            class_name: None,
            align: "center".to_owned(),
            direction: "ltr".to_owned(),
            hide_code: false,
            chrome_less_on_mobile: false,
            preview_type: "example".to_owned(),
        }
    }
}

/// Extracts `<ComponentPreview ... />` full attribute specs in document order,
/// respecting quoted attribute values (including `>` inside Tailwind arbitrary
/// selectors) and skipping fenced code blocks.
pub fn extract_component_preview_specs(markdown: &str) -> Vec<PreviewSpec> {
    let mut stripped = String::with_capacity(markdown.len());
    let mut in_fence = false;
    for line in markdown.lines() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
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
        if let Some(spec) = parse_preview_attrs(tag_body) {
            previews.push(spec);
        }
        pos = i + 1;
    }

    previews
}

/// Extracts `<ComponentPreview ... name="..." ... />` preview names in document order.
#[allow(dead_code)]
pub fn extract_component_previews(markdown: &str) -> Vec<String> {
    extract_component_preview_specs(markdown)
        .into_iter()
        .map(|s| s.name)
        .collect()
}

fn parse_bool_val(v: Option<&str>) -> bool {
    match v {
        None => true, // bare JSX boolean prop e.g. `hideCode`
        Some(s) => matches!(s.trim(), "true" | "1"),
    }
}

fn parse_preview_attrs(tag_body: &str) -> Option<PreviewSpec> {
    let bytes = tag_body.as_bytes();
    let mut i = 0usize;
    let mut attrs: BTreeMap<&str, Option<&str>> = BTreeMap::new();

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
            attrs.insert(key, None);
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

        attrs.insert(key, Some(value));
    }

    let name = attrs.get("name").and_then(|v| *v)?.to_owned();
    let preview_class_name = attrs
        .get("previewClassName")
        .or_else(|| attrs.get("preview_class_name"))
        .and_then(|v| *v)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let class_name = attrs
        .get("className")
        .or_else(|| attrs.get("class"))
        .and_then(|v| *v)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let align = attrs
        .get("align")
        .and_then(|v| *v)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("center")
        .to_owned();
    let direction = attrs
        .get("direction")
        .and_then(|v| *v)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("ltr")
        .to_owned();
    let hide_code = attrs
        .get("hideCode")
        .or_else(|| attrs.get("hide_code"))
        .map(|v| parse_bool_val(*v))
        .unwrap_or(false);
    let chrome_less_on_mobile = attrs
        .get("chromeLessOnMobile")
        .or_else(|| attrs.get("chrome_less_on_mobile"))
        .map(|v| parse_bool_val(*v))
        .unwrap_or(false);
    let preview_type = attrs
        .get("type")
        .and_then(|v| *v)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("example")
        .to_owned();

    Some(PreviewSpec {
        name,
        preview_class_name,
        class_name,
        align,
        direction,
        hide_code,
        chrome_less_on_mobile,
        preview_type,
    })
}

// ---------------------------------------------------------------------------
// Frontmatter & Heading Helpers (Axes 1 & 3)
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone)]
struct ParsedFrontmatter<'a> {
    doc_link: Option<String>,
    api_link: Option<String>,
    body: &'a str,
}

fn split_frontmatter(markdown: &str) -> ParsedFrontmatter<'_> {
    let trimmed = markdown.trim_start_matches('\u{feff}');
    let Some(rest) = trimmed
        .strip_prefix("---\n")
        .or_else(|| trimmed.strip_prefix("---\r\n"))
    else {
        return ParsedFrontmatter {
            body: markdown,
            ..Default::default()
        };
    };
    let end = rest
        .find("\n---\n")
        .map(|i| (i, 5))
        .or_else(|| rest.find("\r\n---\r\n").map(|i| (i, 7)))
        .or_else(|| rest.strip_suffix("\n---").map(|p| (p.len(), 4)));
    let Some((end_idx, delim_len)) = end else {
        return ParsedFrontmatter {
            body: markdown,
            ..Default::default()
        };
    };
    let fm = &rest[..end_idx];
    let body = if end_idx + delim_len <= rest.len() {
        &rest[end_idx + delim_len..]
    } else {
        ""
    };
    let mut doc_link = None;
    let mut api_link = None;
    let mut in_links = false;
    for raw_line in fm.lines() {
        let is_indented = raw_line.starts_with(' ') || raw_line.starts_with('\t');
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if is_indented && in_links {
            if let Some(val) = line.strip_prefix("doc:") {
                doc_link = Some(val.trim().trim_matches('"').trim_matches('\'').to_owned());
            } else if let Some(val) = line.strip_prefix("api:") {
                api_link = Some(val.trim().trim_matches('"').trim_matches('\'').to_owned());
            }
            continue;
        }
        in_links = line == "links:";
    }
    ParsedFrontmatter {
        doc_link,
        api_link,
        body,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocHeadings {
    pub h2s: Vec<String>,
    pub h3s_by_h2: BTreeMap<String, Vec<String>>,
}

/// Extracts non-fenced `## ` and `### ` headings (ignoring `### ` under `## API Reference`).
/// When `is_local` is true and frontmatter defines `links.api` without a manual `## API Reference`,
/// synthesizes the auto-emitted `API Reference` H2 matching `site/build.rs`.
pub fn extract_headings(markdown: &str, is_local: bool) -> DocHeadings {
    let fm = split_frontmatter(markdown);
    let mut in_fence = false;
    let mut h2s = Vec::new();
    let mut h3s_by_h2: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut cur_h2: Option<String> = None;

    for line in fm.body.lines() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if let Some(h2) = line.strip_prefix("## ") {
            let title = h2.trim().to_owned();
            cur_h2 = Some(title.clone());
            h2s.push(title);
        } else if let Some(h3) = line.strip_prefix("### ") {
            if let Some(ref parent) = cur_h2 {
                if parent != "API Reference" {
                    h3s_by_h2
                        .entry(parent.clone())
                        .or_default()
                        .push(h3.trim().to_owned());
                }
            }
        }
    }

    if is_local && fm.api_link.is_some() && !h2s.iter().any(|h| h == "API Reference") {
        h2s.push("API Reference".to_owned());
    }

    DocHeadings { h2s, h3s_by_h2 }
}

/// Axis 1: Audits H2/H3 heading sequence parity for a shared component page.
pub fn audit_headings_page(
    page: &str,
    local_md: &str,
    ref_md: &str,
    heading_allowlist: &[HeadingAllowlist],
    violations: &mut Vec<String>,
) {
    let local = extract_headings(local_md, true);
    let reference = extract_headings(ref_md, false);

    let entry = heading_allowlist.iter().find(|e| e.page == page);
    let allowed_extra: BTreeSet<&str> = entry
        .map(|e| e.allowed_extra_h2.iter().copied().collect())
        .unwrap_or_default();
    let allowed_missing: BTreeSet<&str> = entry
        .map(|e| e.allowed_missing_h2.iter().copied().collect())
        .unwrap_or_default();
    let rename_l2r: BTreeMap<&str, &str> = entry
        .map(|e| e.renamed_h2.iter().copied().collect())
        .unwrap_or_default();
    let rename_r2l: BTreeMap<&str, &str> = entry
        .map(|e| e.renamed_h2.iter().map(|(l, r)| (*r, *l)).collect())
        .unwrap_or_default();
    let allow_order = entry.map(|e| e.allow_h2_order_override).unwrap_or(false);
    let allow_h3 = entry.map(|e| e.allow_h3_override).unwrap_or(false);

    let ref_set: BTreeSet<&str> = reference.h2s.iter().map(String::as_str).collect();
    let local_set: BTreeSet<&str> = local.h2s.iter().map(String::as_str).collect();

    let mut extra_h2 = Vec::new();
    for h in &local.h2s {
        let canonical = rename_l2r.get(h.as_str()).copied().unwrap_or(h.as_str());
        if !ref_set.contains(canonical) && !allowed_extra.contains(h.as_str()) {
            extra_h2.push(h.as_str());
        }
    }
    if !extra_h2.is_empty() {
        violations.push(format!(
            "[{page}] [axis1:headings] unlisted extra H2 heading(s): {extra_h2:?}"
        ));
    }

    let mut missing_h2 = Vec::new();
    for h in &reference.h2s {
        let local_equiv = rename_r2l.get(h.as_str()).copied().unwrap_or(h.as_str());
        if !local_set.contains(local_equiv) && !allowed_missing.contains(h.as_str()) {
            missing_h2.push(h.as_str());
        }
    }
    if !missing_h2.is_empty() {
        violations.push(format!(
            "[{page}] [axis1:headings] unlisted missing H2 heading(s): {missing_h2:?}"
        ));
    }

    if !allow_order {
        let common_local: Vec<&str> = local
            .h2s
            .iter()
            .filter_map(|h| {
                let canonical = rename_l2r.get(h.as_str()).copied().unwrap_or(h.as_str());
                ref_set.contains(canonical).then_some(canonical)
            })
            .collect();
        let mut seen_ref = BTreeSet::new();
        let common_ref: Vec<&str> = reference
            .h2s
            .iter()
            .filter_map(|h| {
                let local_equiv = rename_r2l.get(h.as_str()).copied().unwrap_or(h.as_str());
                if local_set.contains(local_equiv) && seen_ref.insert(h.as_str()) {
                    Some(h.as_str())
                } else {
                    None
                }
            })
            .collect();
        if common_local != common_ref {
            violations.push(format!(
                "[{page}] [axis1:headings] H2 order mismatch: local={common_local:?}, upstream={common_ref:?}"
            ));
        }
    }

    if !allow_h3 {
        // Compare H3 lists under every matched H2
        for h in &local.h2s {
            let canonical = rename_l2r.get(h.as_str()).copied().unwrap_or(h.as_str());
            if !ref_set.contains(canonical) {
                continue;
            }
            let l_h3 = local.h3s_by_h2.get(h).map(Vec::as_slice).unwrap_or(&[]);
            let r_h3 = reference
                .h3s_by_h2
                .get(canonical)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            if l_h3 != r_h3 {
                violations.push(format!(
                    "[{page}] [axis1:headings] H3 mismatch under `## {h}`: local={l_h3:?}, upstream={r_h3:?}"
                ));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Axis 2: Preview Attribute Diffing
// ---------------------------------------------------------------------------

pub fn audit_preview_attrs_page(
    page: &str,
    local_specs: &[PreviewSpec],
    ref_specs: &[PreviewSpec],
    page_allowlist: Option<&PageAllowlist>,
    attr_allowlist: &[PreviewAttrAllowlist],
    violations: &mut Vec<String>,
) {
    let rename_l2r: BTreeMap<&str, &str> = page_allowlist
        .map(|e| e.renamed_pairs.iter().copied().collect())
        .unwrap_or_default();
    let allowed_extra: BTreeSet<&str> = page_allowlist
        .map(|e| e.allowed_extra.iter().copied().collect())
        .unwrap_or_default();
    let ref_by_name: BTreeMap<&str, &PreviewSpec> =
        ref_specs.iter().map(|s| (s.name.as_str(), s)).collect();

    let is_attr_allowed = |preview_name: &str, attr: &str| {
        attr_allowlist
            .iter()
            .any(|a| a.page == page && a.preview_name == preview_name && a.attr == attr)
    };

    for l in local_specs {
        if allowed_extra.contains(l.name.as_str()) {
            continue;
        }
        let target_ref_name = rename_l2r
            .get(l.name.as_str())
            .copied()
            .unwrap_or(l.name.as_str());
        let Some(r) = ref_by_name.get(target_ref_name) else {
            continue;
        };

        if l.preview_class_name != r.preview_class_name
            && !is_attr_allowed(&l.name, "previewClassName")
        {
            violations.push(format!(
                "[{page}] [axis2:preview-attrs] `{}` previewClassName mismatch: local={:?}, upstream={:?}",
                l.name, l.preview_class_name, r.preview_class_name
            ));
        }
        if l.class_name != r.class_name && !is_attr_allowed(&l.name, "className") {
            violations.push(format!(
                "[{page}] [axis2:preview-attrs] `{}` className mismatch: local={:?}, upstream={:?}",
                l.name, l.class_name, r.class_name
            ));
        }
        if l.align != r.align && !is_attr_allowed(&l.name, "align") {
            violations.push(format!(
                "[{page}] [axis2:preview-attrs] `{}` align mismatch: local={:?}, upstream={:?}",
                l.name, l.align, r.align
            ));
        }
        if l.direction != r.direction && !is_attr_allowed(&l.name, "direction") {
            violations.push(format!(
                "[{page}] [axis2:preview-attrs] `{}` direction mismatch: local={:?}, upstream={:?}",
                l.name, l.direction, r.direction
            ));
        }
        if l.hide_code != r.hide_code && !is_attr_allowed(&l.name, "hideCode") {
            violations.push(format!(
                "[{page}] [axis2:preview-attrs] `{}` hideCode mismatch: local={}, upstream={}",
                l.name, l.hide_code, r.hide_code
            ));
        }
        if l.chrome_less_on_mobile != r.chrome_less_on_mobile
            && !is_attr_allowed(&l.name, "chromeLessOnMobile")
        {
            violations.push(format!(
                "[{page}] [axis2:preview-attrs] `{}` chromeLessOnMobile mismatch: local={}, upstream={}",
                l.name, l.chrome_less_on_mobile, r.chrome_less_on_mobile
            ));
        }
        if l.preview_type != r.preview_type && !is_attr_allowed(&l.name, "type") {
            violations.push(format!(
                "[{page}] [axis2:preview-attrs] `{}` type mismatch: local={:?}, upstream={:?}",
                l.name, l.preview_type, r.preview_type
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// Axis 3: `## Usage` 2-Block Structure + Frontmatter `links:` SSoT Check
// ---------------------------------------------------------------------------

fn validate_ssot_link(page: &str, kind: &str, raw: &str, violations: &mut Vec<String>) {
    if raw.contains("monoxus.com") {
        violations.push(format!(
            "[{page}] [axis3:links] dead `monoxus.com` URL in frontmatter `links.{kind}`: `{raw}`"
        ));
        return;
    }
    if raw.contains("monoxus-site.gocoder7.workers.dev") {
        violations.push(format!(
            "[{page}] [axis3:links] hardcoded workers.dev origin in frontmatter `links.{kind}`: use `monoxus:<slug>` SSoT shorthand instead of `{raw}`"
        ));
        return;
    }
    if let Some(rest) = raw.strip_prefix("monoxus:") {
        let (slug, frag) = match rest.split_once('#') {
            Some((s, f)) => (s, Some(f)),
            None => (rest, None),
        };
        let valid_slug = !slug.is_empty()
            && slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !valid_slug {
            violations.push(format!(
                "[{page}] [axis3:links] invalid `monoxus:` slug in `links.{kind}`: `{raw}`"
            ));
        }
        if let Some(f) = frag {
            if f.is_empty() || f.chars().any(char::is_whitespace) {
                violations.push(format!(
                    "[{page}] [axis3:links] invalid `monoxus:` fragment in `links.{kind}`: `{raw}`"
                ));
            }
        }
    } else if !raw.starts_with("https://") {
        violations.push(format!(
            "[{page}] [axis3:links] unsupported `links.{kind}` value `{raw}`: expected `monoxus:<slug>[#<frag>]` or `https://...`"
        ));
    }
}

fn extract_rust_fences(section: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut in_rust = false;
    let mut in_other = false;
    let mut current = String::new();
    for line in section.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            if in_rust {
                blocks.push(std::mem::take(&mut current));
                in_rust = false;
            } else if in_other {
                in_other = false;
            } else if t.starts_with("```rust") {
                in_rust = true;
            } else {
                in_other = true;
            }
            continue;
        }
        if in_rust {
            current.push_str(line);
            current.push('\n');
        }
    }
    blocks
}

fn extract_h2_section<'a>(body: &'a str, target_h2: &str) -> Option<&'a str> {
    let mut in_fence = false;
    let mut start: Option<usize> = None;
    let mut offset = 0usize;
    for line in body.split_inclusive('\n') {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
        } else if !in_fence && line.starts_with("## ") {
            let title = line[3..].trim();
            if start.is_none() {
                if title == target_h2 {
                    start = Some(offset);
                }
            } else {
                return Some(&body[start.unwrap()..offset]);
            }
        }
        offset += line.len();
    }
    start.map(|s| &body[s..])
}

fn check_usage_pair(page: &str, label: &str, blocks: &[String], violations: &mut Vec<String>) {
    if blocks.len() != 2 {
        violations.push(format!(
            "[{page}] [axis3:usage] {label} expected 2 fenced `rust` blocks (imports + rsx!), found {}",
            blocks.len()
        ));
        return;
    }
    let b1 = blocks[0].trim();
    let b2 = blocks[1].trim();
    if !b1.starts_with("use ") || b1.contains("rsx!") || b1.contains("#[component]") {
        violations.push(format!(
            "[{page}] [axis3:usage] {label} block 1 must contain `use ...;` imports only"
        ));
    }
    if !b2.contains("rsx!") || b2.contains("#[component]") || b2.contains("pub fn Example") {
        violations.push(format!(
            "[{page}] [axis3:usage] {label} block 2 must be an `rsx!` snippet without `#[component] pub fn Example`"
        ));
    }
}

/// Axis 3: Validates local doc frontmatter `links:` SSoT, Category 1 no-duplicate-API-table rule,
/// and 2-block `## Usage` structure.
pub fn audit_local_doc_hygiene(page: &str, markdown: &str, violations: &mut Vec<String>) {
    let fm = split_frontmatter(markdown);

    // 1. Validate frontmatter links SSoT
    if let Some(ref doc) = fm.doc_link {
        validate_ssot_link(page, "doc", doc, violations);
    }
    if let Some(ref api) = fm.api_link {
        validate_ssot_link(page, "api", api, violations);
    }
    // Reject dead monoxus.com anywhere in body
    if fm.body.contains("https://monoxus.com") || fm.body.contains("http://monoxus.com") {
        violations.push(format!(
            "[{page}] [axis3:links] dead `monoxus.com` URL found in markdown body"
        ));
    }

    // 2. Category 1 primitive-backed pages must not duplicate manual `## API Reference`
    let has_manual_api = extract_h2_section(fm.body, "API Reference").is_some();
    if let Some(ref api) = fm.api_link {
        if api.starts_with("monoxus:")
            && !CAT2_MANUAL_API_PAGES.contains(&page)
            && has_manual_api
        {
            violations.push(format!(
                "[{page}] [axis3:api-ssot] Category 1 `monoxus:` page must not duplicate manual `## API Reference` (auto-emitted by site/build.rs)"
            ));
        }
    }

    // 3. Validate `## Usage` 2-block structure
    if let Some(usage_sec) = extract_h2_section(fm.body, "Usage") {
        if page == "sidebar" {
            let blocks = extract_rust_fences(usage_sec);
            if blocks.len() < 2
                || !blocks[0].contains("Sidebar::Provider")
                || !blocks[1].contains("Sidebar::Root")
            {
                violations.push(format!(
                    "[{page}] [axis3:usage] sidebar Usage must contain 2 layout blocks using `Sidebar::Provider` / `Sidebar::Root`"
                ));
            }
        } else if page == "date-picker" {
            // Split into ### subsections
            let mut subsecs: Vec<(&str, String)> = Vec::new();
            let mut cur_sub: Option<&str> = None;
            let mut buf = String::new();
            let mut in_fence = false;
            for line in usage_sec.lines() {
                let t = line.trim_start();
                if t.starts_with("```") {
                    in_fence = !in_fence;
                }
                if !in_fence && line.starts_with("### ") {
                    if let Some(name) = cur_sub {
                        subsecs.push((name, std::mem::take(&mut buf)));
                    }
                    cur_sub = Some(line[4..].trim());
                } else if cur_sub.is_some() {
                    buf.push_str(line);
                    buf.push('\n');
                }
            }
            if let Some(name) = cur_sub {
                subsecs.push((name, buf));
            }
            if subsecs.is_empty() {
                violations.push(format!(
                    "[{page}] [axis3:usage] expected `###` subsections in date-picker Usage"
                ));
            }
            for (sub_name, sub_body) in subsecs {
                let blocks = extract_rust_fences(&sub_body);
                check_usage_pair(page, sub_name, &blocks, violations);
            }
        } else {
            let blocks = extract_rust_fences(usage_sec);
            check_usage_pair(page, "## Usage", &blocks, violations);
        }
    }
}

// ---------------------------------------------------------------------------
// Axis 4: Demo `.rs` vs Upstream `.tsx` Layout/Size Class Drift Detector
// ---------------------------------------------------------------------------

fn is_layout_size_token(tok: &str) -> bool {
    let mut s = tok;
    loop {
        if let Some(rest) = s
            .strip_prefix("sm:")
            .or_else(|| s.strip_prefix("md:"))
            .or_else(|| s.strip_prefix("lg:"))
            .or_else(|| s.strip_prefix("xl:"))
            .or_else(|| s.strip_prefix("2xl:"))
        {
            s = rest;
            continue;
        }
        if (s.starts_with("min-[") || s.starts_with("max-[")) && s.contains("]:") {
            if let Some(idx) = s.find("]:") {
                s = &s[idx + 2..];
                continue;
            }
        }
        break;
    }
    s.starts_with("max-w-")
        || s.starts_with("min-w-")
        || s.starts_with("w-")
        || s.starts_with("h-")
        || s.starts_with("min-h-")
        || s.starts_with("max-h-")
        || s.starts_with("p-")
        || s.starts_with("px-")
        || s.starts_with("py-")
        || s.starts_with("gap-")
        || s.starts_with("rounded-")
}

fn extract_quoted_strings_after(src: &str, marker: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut pos = 0usize;
    while let Some(rel) = src[pos..].find(marker) {
        let mut i = pos + rel + marker.len();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'"' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                i += 1;
            }
            out.push(src[start..i.min(bytes.len())].to_owned());
            pos = (i + 1).min(bytes.len());
        } else {
            pos = i.min(bytes.len());
        }
    }
    out
}

fn extract_cn_strings(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut pos = 0usize;
    while let Some(rel) = src[pos..].find("className={cn(") {
        let mut i = pos + rel + "className={cn(".len();
        let mut depth = 1usize;
        let start = i;
        while i < bytes.len() && depth > 0 {
            match bytes[i] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            i += 1;
        }
        let inner = &src[start..i.saturating_sub(1)];
        let ib = inner.as_bytes();
        let mut j = 0usize;
        while j < ib.len() {
            if ib[j] == b'"' {
                j += 1;
                let s0 = j;
                while j < ib.len() && ib[j] != b'"' {
                    if ib[j] == b'\\' && j + 1 < ib.len() {
                        j += 2;
                        continue;
                    }
                    j += 1;
                }
                out.push(inner[s0..j.min(ib.len())].to_owned());
            }
            j += 1;
        }
        pos = i.min(bytes.len());
    }
    out
}

fn extract_all_tokens(src: &str, is_rs: bool) -> BTreeSet<String> {
    let mut toks = BTreeSet::new();
    let strings = if is_rs {
        extract_quoted_strings_after(src, "class:")
    } else {
        let mut s = extract_quoted_strings_after(src, "className=");
        s.extend(extract_cn_strings(src));
        s
    };
    for s in strings {
        for tok in s.split_whitespace() {
            toks.insert(tok.to_owned());
        }
    }
    toks
}

/// Compares layout/sizing classes between a local `.rs` demo and its upstream `.tsx` counterpart,
/// applying benign Dioxus normalizations (`size-12` == `h-12 w-12`, `gap-2` == `space-x-2`, `h-40!` == `h-40`).
pub fn diff_demo_layout_classes(rs_src: &str, tsx_src: &str) -> (Vec<String>, Vec<String>) {
    let rs_all = extract_all_tokens(rs_src, true);
    let tsx_all = extract_all_tokens(tsx_src, false);

    let mut rs_layout: BTreeSet<String> = rs_all
        .iter()
        .filter(|t| is_layout_size_token(t))
        .map(|t| t.trim_end_matches('!').to_owned())
        .collect();
    let mut tsx_layout: BTreeSet<String> = tsx_all
        .iter()
        .filter(|t| is_layout_size_token(t))
        .map(|t| t.trim_end_matches('!').to_owned())
        .collect();

    // Benign normalizations:
    // 1. `size-12` in .rs is equivalent to `h-12 w-12` in .tsx
    if rs_all.contains("size-12") && tsx_layout.contains("h-12") && tsx_layout.contains("w-12") {
        tsx_layout.remove("h-12");
        tsx_layout.remove("w-12");
    }
    // 2. `gap-2` in .rs is equivalent to `space-x-2` in .tsx
    if rs_layout.contains("gap-2") && !tsx_layout.contains("gap-2") && tsx_all.contains("space-x-2") {
        rs_layout.remove("gap-2");
    }

    let only_rs: Vec<String> = rs_layout.difference(&tsx_layout).cloned().collect();
    let only_tsx: Vec<String> = tsx_layout.difference(&rs_layout).cloned().collect();
    (only_rs, only_tsx)
}

fn parse_demos_registry(demos_dir: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mod_rs = demos_dir.join("mod.rs");
    let src = fs::read_to_string(&mod_rs)
        .with_context(|| format!("failed to read {}", mod_rs.display()))?;
    let mut map = BTreeMap::new();

    let mut current_group: Option<String> = None;
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.contains("[feature =") && trimmed.ends_with('{') {
            if let Some(group) = trimmed.split_whitespace().next() {
                current_group = Some(group.to_owned());
            }
            continue;
        }
        if trimmed == "}" || trimmed == "}," {
            current_group = None;
            continue;
        }
        if let Some(ref group) = current_group {
            if let Some(rest) = trimmed.strip_prefix('"') {
                if let Some((name, after_name)) = rest.split_once('"') {
                    if let Some((_, rhs)) = after_name.split_once("=>") {
                        if let Some((sub_mod, _)) = rhs.trim().split_once("::") {
                            let path = demos_dir.join(group).join(format!("{}.rs", sub_mod.trim()));
                            if path.exists() {
                                map.insert(name.to_owned(), path);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(map)
}

fn audit_demo_classes(
    site_demos_dir: &Path,
    reference_examples_dir: &Path,
    violations: &mut Vec<String>,
) -> Result<usize> {
    if !site_demos_dir.exists() || !reference_examples_dir.exists() {
        return Ok(0);
    }
    let allowlist: BTreeSet<&str> = DEMO_CLASS_ALLOWLIST.iter().copied().collect();
    let demo_map = parse_demos_registry(site_demos_dir)?;
    let mut checked = 0usize;

    for (name, rs_path) in &demo_map {
        let tsx_path = reference_examples_dir.join(format!("{name}.tsx"));
        if !tsx_path.exists() {
            continue;
        }
        checked += 1;
        if allowlist.contains(name.as_str()) {
            continue;
        }
        let rs_src = fs::read_to_string(rs_path)
            .with_context(|| format!("failed to read {}", rs_path.display()))?;
        let tsx_src = fs::read_to_string(&tsx_path)
            .with_context(|| format!("failed to read {}", tsx_path.display()))?;
        let (only_rs, only_tsx) = diff_demo_layout_classes(&rs_src, &tsx_src);
        if !only_rs.is_empty() || !only_tsx.is_empty() {
            violations.push(format!(
                "[{name}] [axis4:demo-classes] layout/size class drift: +rs={only_rs:?}, +tsx={only_tsx:?}"
            ));
        }
    }
    Ok(checked)
}

// ---------------------------------------------------------------------------
// Unified Audit Summary & Entry Point
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct AuditSummary {
    pub shared_pages: usize,
    pub strict_identical_pages: usize,
    pub allowlisted_pages: usize,
    pub local_only_pages: usize,
    pub reference_only_pages: usize,
    pub local_docs_checked: usize,
    pub demos_checked: usize,
    pub reference_skipped: bool,
    pub violations: Vec<String>,
}

fn load_docs_dir(dir: &Path, ext: &str) -> Result<BTreeMap<String, String>> {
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
        map.insert(stem.to_owned(), content);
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
            audit_allowlisted_page(
                page,
                local_previews,
                ref_previews,
                entry,
                &mut summary.violations,
            );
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

fn derive_site_demos_dir(site_docs_dir: &Path) -> Option<PathBuf> {
    // `<root>/site/content/components` -> `<root>/site/src/demos`
    let site_dir = site_docs_dir.parent()?.parent()?;
    Some(site_dir.join("src/demos"))
}

fn derive_reference_examples_dir(reference_docs_dir: &Path) -> Option<PathBuf> {
    // `.../apps/v4/content/docs/components/base` -> `.../apps/v4/examples/base`
    let v4_dir = reference_docs_dir
        .parent()? // components
        .parent()? // docs
        .parent()? // content
        .parent()?; // v4
    Some(v4_dir.join("examples/base"))
}

pub fn run_audit_docs_parity(
    site_docs_dir: &Path,
    reference_docs_dir: &Path,
    allow_missing_reference: bool,
) -> Result<AuditSummary> {
    let local_docs = load_docs_dir(site_docs_dir, "md")?;

    // Axis 3 runs unconditionally on all local docs (even when --allow-missing-reference is used).
    let mut local_violations = Vec::new();
    for (page, md) in &local_docs {
        audit_local_doc_hygiene(page, md, &mut local_violations);
    }

    if !reference_docs_dir.exists() && allow_missing_reference {
        eprintln!(
            "warning: reference docs directory {} not found; skipping upstream reference parity checks (--allow-missing-reference).",
            reference_docs_dir.display()
        );
        let summary = AuditSummary {
            local_docs_checked: local_docs.len(),
            reference_skipped: true,
            violations: local_violations,
            ..Default::default()
        };
        if !summary.violations.is_empty() {
            let mut msg = format!(
                "docs parity audit (local-only) failed with {} violation(s):\n",
                summary.violations.len()
            );
            for v in &summary.violations {
                msg.push_str("  - ");
                msg.push_str(v);
                msg.push('\n');
            }
            bail!(msg);
        }
        return Ok(summary);
    }

    let ref_docs = load_docs_dir(reference_docs_dir, "mdx")?;

    let local_specs: BTreeMap<String, Vec<PreviewSpec>> = local_docs
        .iter()
        .map(|(k, v)| (k.clone(), extract_component_preview_specs(v)))
        .collect();
    let ref_specs: BTreeMap<String, Vec<PreviewSpec>> = ref_docs
        .iter()
        .map(|(k, v)| (k.clone(), extract_component_preview_specs(v)))
        .collect();

    let local_names: BTreeMap<String, Vec<String>> = local_specs
        .iter()
        .map(|(k, v)| (k.clone(), v.iter().map(|s| s.name.clone()).collect()))
        .collect();
    let ref_names: BTreeMap<String, Vec<String>> = ref_specs
        .iter()
        .map(|(k, v)| (k.clone(), v.iter().map(|s| s.name.clone()).collect()))
        .collect();

    let mut summary = audit_preview_maps(
        &local_names,
        &ref_names,
        ALLOW_LOCAL_ONLY_PAGES,
        ALLOW_REFERENCE_ONLY_PAGES,
        PAGE_ALLOWLIST,
    );
    summary.local_docs_checked = local_docs.len();
    summary.violations.extend(local_violations);

    let page_allowlist_map: BTreeMap<&str, &PageAllowlist> =
        PAGE_ALLOWLIST.iter().map(|e| (e.page, e)).collect();

    for (page, local_md) in &local_docs {
        let Some(ref_md) = ref_docs.get(page) else {
            continue;
        };
        // Axis 1: H2/H3 heading parity
        audit_headings_page(
            page,
            local_md,
            ref_md,
            HEADING_ALLOWLIST,
            &mut summary.violations,
        );
        // Axis 2: Full <ComponentPreview> attribute parity
        audit_preview_attrs_page(
            page,
            &local_specs[page],
            &ref_specs[page],
            page_allowlist_map.get(page.as_str()).copied(),
            PREVIEW_ATTR_ALLOWLIST,
            &mut summary.violations,
        );
    }

    // Axis 4: Demo .rs vs upstream .tsx layout/size class drift detector
    if let (Some(demos_dir), Some(ref_ex_dir)) = (
        derive_site_demos_dir(site_docs_dir),
        derive_reference_examples_dir(reference_docs_dir),
    ) {
        summary.demos_checked =
            audit_demo_classes(&demos_dir, &ref_ex_dir, &mut summary.violations)?;
    }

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
        let specs = extract_component_preview_specs(md);
        assert_eq!(
            specs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            vec!["chart-demo", "chart-example"]
        );
        assert!(specs[0].hide_code);
        assert_eq!(
            specs[0].class_name.as_deref(),
            Some("theme-blue [&_.preview>div]:w-full [&_.preview>div]:border-none")
        );
        assert_eq!(specs[1].preview_class_name.as_deref(), Some("h-80"));
        assert!(!specs[1].hide_code);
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

    #[test]
    fn axis1_detects_stray_accessibility_and_heading_order_mismatch() {
        let local_md = "---\ntitle: Accordion\nlinks:\n  doc: monoxus:accordion\n  api: monoxus:accordion#api-reference\n---\n\n## Usage\n\n## Installation\n\n## Accessibility\n";
        let ref_md = "---\ntitle: Accordion\n---\n\n## Installation\n\n## Usage\n\n## API Reference\n";
        let mut violations = Vec::new();
        audit_headings_page("accordion", local_md, ref_md, &[], &mut violations);
        assert!(
            violations
                .iter()
                .any(|v| v.contains("[axis1:headings]") && v.contains("Accessibility")),
            "expected stray Accessibility violation, got: {violations:?}"
        );
        assert!(
            violations
                .iter()
                .any(|v| v.contains("[axis1:headings]") && v.contains("order mismatch")),
            "expected heading order violation, got: {violations:?}"
        );
    }

    #[test]
    fn axis2_detects_preview_attribute_mismatch() {
        let local = vec![PreviewSpec {
            preview_class_name: Some("h-auto".to_owned()),
            ..PreviewSpec::simple("bubble-demo")
        }];
        let reference = vec![PreviewSpec {
            preview_class_name: Some("h-auto theme-blue".to_owned()),
            hide_code: true,
            ..PreviewSpec::simple("bubble-demo")
        }];
        let mut violations = Vec::new();
        audit_preview_attrs_page("bubble", &local, &reference, None, &[], &mut violations);
        assert!(
            violations
                .iter()
                .any(|v| v.contains("[axis2:preview-attrs]") && v.contains("previewClassName")),
            "expected previewClassName mismatch, got: {violations:?}"
        );
        assert!(
            violations
                .iter()
                .any(|v| v.contains("[axis2:preview-attrs]") && v.contains("hideCode")),
            "expected hideCode mismatch, got: {violations:?}"
        );
    }

    #[test]
    fn axis3_detects_single_block_usage_dead_url_and_duplicate_api_table() {
        let bad_md = r#"---
title: Accordion
links:
  doc: https://monoxus.com/docs/components/accordion
  api: monoxus:accordion#api-reference
---

## Usage

```rust showLineNumbers
use shadcn_dioxus::Accordion;
#[component]
pub fn Example() -> Element { rsx! { Accordion::Root {} } }
```

## API Reference

| Prop | Type |
| --- | --- |
"#;
        let mut violations = Vec::new();
        audit_local_doc_hygiene("accordion", bad_md, &mut violations);
        assert!(
            violations
                .iter()
                .any(|v| v.contains("[axis3:links]") && v.contains("monoxus.com")),
            "expected dead URL violation, got: {violations:?}"
        );
        assert!(
            violations.iter().any(|v| v.contains("[axis3:api-ssot]")),
            "expected duplicate API table violation, got: {violations:?}"
        );
        assert!(
            violations.iter().any(|v| v.contains("[axis3:usage]")),
            "expected 1-block Usage violation, got: {violations:?}"
        );
    }

    #[test]
    fn axis4_detects_demo_layout_drift_and_normalizes_benign_equivalents() {
        let rs_drift = r#"rsx! { div { class: "w-full max-w-sm gap-2", "Hi" } }"#;
        let tsx_drift = r#"<div className="w-full max-w-xs gap-2">Hi</div>"#;
        let (only_rs, only_tsx) = diff_demo_layout_classes(rs_drift, tsx_drift);
        assert_eq!(only_rs, vec!["max-w-sm"]);
        assert_eq!(only_tsx, vec!["max-w-xs"]);

        let rs_benign = r#"rsx! { div { class: "size-12 rounded-full gap-2" } }"#;
        let tsx_benign = r#"<div className="h-12 w-12 rounded-full space-x-2" />"#;
        let (only_rs_b, only_tsx_b) = diff_demo_layout_classes(rs_benign, tsx_benign);
        assert!(only_rs_b.is_empty() && only_tsx_b.is_empty());
    }
}
