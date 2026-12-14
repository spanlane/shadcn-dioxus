use std::fmt::Write as _;

use anyhow::{Result, bail};
use shadcn_dioxus_schema::{CargoDependency, ICON_LIBRARIES, RegistryItem};

/// Machine-readable header comment embedded at the top of generated `icons.rs` modules.
pub const ICON_LIBRARY_MARKER_PREFIX: &str = "// shadcn-dioxus-icon-library: ";

/// All 31 canonical Dioxus icon component names exported by `icons.rs`.
pub const ICON_COMPONENT_NAMES: &[&str] = &[
    "ArrowDown",
    "ArrowUpRight",
    "Bold",
    "Bookmark",
    "Calendar",
    "Check",
    "ChevronDown",
    "ChevronLeft",
    "ChevronRight",
    "ChevronUp",
    "ChevronsUpDown",
    "Circle",
    "CircleCheck",
    "Globe",
    "GripVertical",
    "Info",
    "Italic",
    "Loader2",
    "Minus",
    "MoreHorizontal",
    "OctagonX",
    "PanelLeft",
    "Plus",
    "Save",
    "Search",
    "Star",
    "StarHalf",
    "Terminal",
    "TriangleAlert",
    "Underline",
    "X",
];

/// Returns `true` if `pack` is one of the 5 supported icon libraries.
pub fn is_supported_icon_library(pack: &str) -> bool {
    ICON_LIBRARIES.contains(&pack)
}

/// Returns `true` when `icon_library` is a non-Lucide supported pack that regenerates
/// inline SVGs without importing `shadcn_core`.
pub fn omits_shadcn_core(icon_library: Option<&str>) -> bool {
    icon_library.is_some_and(|pack| pack != "lucide" && is_supported_icon_library(pack))
}

/// Filters `shadcn-core` out of flat `dependencies` when a non-Lucide `icon_library`
/// inlines SVGs for `icons` and no other item in `items` requires `shadcn-core`.
pub fn filter_icon_pack_dependencies(
    icon_library: Option<&str>,
    items: &[RegistryItem],
    dependencies: &[String],
) -> Vec<String> {
    if !should_omit_shadcn_core(icon_library, items) {
        return dependencies.to_vec();
    }
    dependencies
        .iter()
        .filter(|spec| dep_crate_name(spec) != "shadcn-core")
        .cloned()
        .collect()
}

/// Filters `shadcn-core` out of structured `cargo_dependencies` when a non-Lucide
/// `icon_library` inlines SVGs for `icons` and no other item in `items` requires `shadcn-core`.
pub fn filter_icon_pack_cargo_dependencies(
    icon_library: Option<&str>,
    items: &[RegistryItem],
    cargo_dependencies: &[CargoDependency],
) -> Vec<CargoDependency> {
    if !should_omit_shadcn_core(icon_library, items) {
        return cargo_dependencies.to_vec();
    }
    cargo_dependencies
        .iter()
        .filter(|dep| dep.name.trim() != "shadcn-core")
        .cloned()
        .collect()
}

fn should_omit_shadcn_core(icon_library: Option<&str>, items: &[RegistryItem]) -> bool {
    if !omits_shadcn_core(icon_library) {
        return false;
    }
    let needed_by_other_item = items.iter().any(|item| {
        if item.name == "icons" {
            return false;
        }
        let in_flat = item
            .dependencies
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .any(|spec| dep_crate_name(spec) == "shadcn-core");
        let in_cargo = item
            .cargo_dependencies
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .any(|dep| dep.name.trim() == "shadcn-core");
        in_flat || in_cargo
    });
    !needed_by_other_item
}

fn dep_crate_name(spec: &str) -> &str {
    let trimmed = spec.trim();
    if let Some(idx) = trimmed.rfind('@') {
        let lhs = trimmed[..idx].trim();
        let rhs = trimmed[idx + 1..].trim();
        if !lhs.is_empty() && !rhs.is_empty() {
            return lhs;
        }
    }
    trimmed
}

/// Returns `true` if `source` looks like a `shadcn-dioxus` icons module (`IconProps` or pack marker).
pub fn is_icons_module_source(source: &str) -> bool {
    detect_icon_library(source).is_some() || source.contains("pub struct IconProps")
}

/// Extracts the icon library name from the `// shadcn-dioxus-icon-library: <pack>` header marker.
pub fn detect_icon_library(source: &str) -> Option<&str> {
    for line in source.lines() {
        if let Some(rest) = line.trim().strip_prefix(ICON_LIBRARY_MARKER_PREFIX) {
            let pack = rest.trim();
            if !pack.is_empty() {
                return Some(pack);
            }
        }
    }
    None
}

/// Regenerates an `icons.rs` module for the requested icon pack (`lucide`, `tabler`,
/// `hugeicons`, `phosphor`, `remixicon`), preserving the alias-rewritten `use ...::cn2;`
/// import line and all 31 component signatures (`IconProps` + dual-host `"shrink-0"`).
pub fn transform_icons_module(source: &str, pack: &str) -> Result<String> {
    if !is_supported_icon_library(pack) {
        bail!(
            "unsupported icon library `{pack}`; expected one of: {}",
            ICON_LIBRARIES.join(", ")
        );
    }

    let cn2_import = extract_cn2_import(source);
    generate_icons_module(pack, &cn2_import)
}

/// Generates a complete, self-contained `icons.rs` module for `pack` using `cn2_import`.
pub fn generate_icons_module(pack: &str, cn2_import: &str) -> Result<String> {
    let spec = match pack {
        "lucide" => &LUCIDE_PACK,
        "tabler" => &TABLER_PACK,
        "hugeicons" => &HUGEICONS_PACK,
        "phosphor" => &PHOSPHOR_PACK,
        "remixicon" => &REMIXICON_PACK,
        other => bail!(
            "unsupported icon library `{other}`; expected one of: {}",
            ICON_LIBRARIES.join(", ")
        ),
    };

    let mut out = String::with_capacity(24 * 1024);
    let _ = writeln!(out, "{ICON_LIBRARY_MARKER_PREFIX}{}", spec.name);
    let _ = writeln!(
        out,
        "//! {} SVG icons rendered as pure Dioxus RSX components.",
        spec.display_name
    );
    let _ = writeln!(out, "//!");
    let _ = writeln!(
        out,
        "//! Generated by `shadcn-dioxus` for icon library `{}`.",
        spec.name
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "use dioxus::prelude::*;");
    let _ = writeln!(out);
    let _ = writeln!(out, "{cn2_import}");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        r#"/// Shared properties for all icon components.
#[derive(Props, Clone, PartialEq, Default)]
pub struct IconProps {{
    /// Additional CSS classes merged with `"shrink-0"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML/SVG attributes forwarded onto the root `<svg>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}}"#
    );

    for icon in spec.icons {
        let name = icon.name;
        let _ = writeln!(out);
        let _ = writeln!(out, "/// {} `{name}` icon.", spec.display_name);
        let _ = writeln!(out, "#[component]");
        let _ = writeln!(out, "pub fn {name}(props: IconProps) -> Element {{");
        if icon.rtl_flip {
            let _ = writeln!(
                out,
                "    let has_rtl_flip = props"
            );
            let _ = writeln!(out, "        .class");
            let _ = writeln!(out, "        .as_deref()");
            let _ = writeln!(
                out,
                "        .is_some_and(|c| c.split_whitespace().any(|t| t == \"cn-rtl-flip\"));"
            );
        }
        let _ = writeln!(out, "    rsx! {{");
        let _ = writeln!(out, "        svg {{");
        let _ = writeln!(out, "            xmlns: \"http://www.w3.org/2000/svg\",");
        let _ = writeln!(out, "            view_box: \"{}\",", spec.view_box);
        let _ = writeln!(out, "            fill: \"{}\",", spec.fill);
        if let Some(stroke) = spec.stroke {
            let _ = writeln!(out, "            stroke: \"{stroke}\",");
        }
        if let Some(stroke_width) = spec.stroke_width {
            let _ = writeln!(out, "            stroke_width: \"{stroke_width}\",");
        }
        if let Some(linecap) = spec.stroke_linecap {
            let _ = writeln!(out, "            stroke_linecap: \"{linecap}\",");
        }
        if let Some(linejoin) = spec.stroke_linejoin {
            let _ = writeln!(out, "            stroke_linejoin: \"{linejoin}\",");
        }
        let _ = writeln!(out, "            \"aria-hidden\": \"true\",");
        if icon.rtl_flip {
            let _ = writeln!(
                out,
                "            class: cn2("
            );
            let _ = writeln!(
                out,
                "                if has_rtl_flip {{ \"shrink-0\" }} else {{ \"shrink-0 cn-rtl-flip\" }},"
            );
            let _ = writeln!(out, "                props.class.as_deref(),");
            let _ = writeln!(out, "            ),");
        } else {
            let _ = writeln!(
                out,
                "            class: cn2(\"shrink-0\", props.class.as_deref()),"
            );
        }
        let _ = writeln!(out, "            ..props.attributes,");
        for shape in icon.shapes {
            let _ = writeln!(out, "            {shape}");
        }
        let _ = writeln!(out, "        }}");
        let _ = writeln!(out, "    }}");
        let _ = writeln!(out, "}}");
    }

    Ok(out)
}

fn extract_cn2_import(source: &str) -> String {
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("use ") && trimmed.ends_with(';') && trimmed.contains("cn2") {
            return trimmed.to_string();
        }
    }
    "use crate::lib::utils::cn2;".to_string()
}

struct IconDef {
    name: &'static str,
    rtl_flip: bool,
    shapes: &'static [&'static str],
}

const fn icon(name: &'static str, shapes: &'static [&'static str]) -> IconDef {
    IconDef {
        name,
        rtl_flip: false,
        shapes,
    }
}

const fn icon_rtl(name: &'static str, shapes: &'static [&'static str]) -> IconDef {
    IconDef {
        name,
        rtl_flip: true,
        shapes,
    }
}

struct IconPackSpec {
    name: &'static str,
    display_name: &'static str,
    view_box: &'static str,
    fill: &'static str,
    stroke: Option<&'static str>,
    stroke_width: Option<&'static str>,
    stroke_linecap: Option<&'static str>,
    stroke_linejoin: Option<&'static str>,
    icons: &'static [IconDef],
}

const LUCIDE_PACK: IconPackSpec = IconPackSpec {
    name: "lucide",
    display_name: "Lucide",
    view_box: "0 0 24 24",
    fill: "none",
    stroke: Some("currentColor"),
    stroke_width: Some("2"),
    stroke_linecap: Some("round"),
    stroke_linejoin: Some("round"),
    icons: &[
        icon(
            "ArrowDown",
            &[r#"path { d: "M12 5v14" }"#, r#"path { d: "m19 12-7 7-7-7" }"#],
        ),
        icon(
            "ArrowUpRight",
            &[r#"path { d: "M7 7h10v10" }"#, r#"path { d: "M7 17 17 7" }"#],
        ),
        icon(
            "Bold",
            &[r#"path { d: "M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8" }"#],
        ),
        icon(
            "Bookmark",
            &[r#"path { d: "M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z" }"#],
        ),
        icon(
            "Calendar",
            &[
                r#"path { d: "M8 2v4" }"#,
                r#"path { d: "M16 2v4" }"#,
                r#"rect { width: "18", height: "18", x: "3", y: "4", rx: "2" }"#,
                r#"path { d: "M3 10h18" }"#,
            ],
        ),
        icon("Check", &[r#"path { d: "M20 6 9 17l-5-5" }"#]),
        icon("ChevronDown", &[r#"path { d: "m6 9 6 6 6-6" }"#]),
        icon("ChevronLeft", &[r#"path { d: "m15 18-6-6 6-6" }"#]),
        icon("ChevronRight", &[r#"path { d: "m9 18 6-6-6-6" }"#]),
        icon("ChevronUp", &[r#"path { d: "m18 15-6-6-6 6" }"#]),
        icon(
            "ChevronsUpDown",
            &[
                r#"path { d: "m7 15 5 5 5-5" }"#,
                r#"path { d: "m7 9 5-5 5 5" }"#,
            ],
        ),
        icon("Circle", &[r#"circle { cx: "12", cy: "12", r: "10" }"#]),
        icon(
            "CircleCheck",
            &[
                r#"circle { cx: "12", cy: "12", r: "10" }"#,
                r#"path { d: "m9 12 2 2 4-4" }"#,
            ],
        ),
        icon(
            "Globe",
            &[
                r#"circle { cx: "12", cy: "12", r: "10" }"#,
                r#"path { d: "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" }"#,
                r#"path { d: "M2 12h20" }"#,
            ],
        ),
        icon(
            "GripVertical",
            &[
                r#"circle { cx: "9", cy: "12", r: "1" }"#,
                r#"circle { cx: "9", cy: "5", r: "1" }"#,
                r#"circle { cx: "9", cy: "19", r: "1" }"#,
                r#"circle { cx: "15", cy: "12", r: "1" }"#,
                r#"circle { cx: "15", cy: "5", r: "1" }"#,
                r#"circle { cx: "15", cy: "19", r: "1" }"#,
            ],
        ),
        icon(
            "Info",
            &[
                r#"circle { cx: "12", cy: "12", r: "10" }"#,
                r#"path { d: "M12 16v-4" }"#,
                r#"path { d: "M12 8h.01" }"#,
            ],
        ),
        icon(
            "Italic",
            &[
                r#"line { x1: "19", x2: "10", y1: "4", y2: "4" }"#,
                r#"line { x1: "14", x2: "5", y1: "20", y2: "20" }"#,
                r#"line { x1: "15", x2: "9", y1: "4", y2: "20" }"#,
            ],
        ),
        icon(
            "Loader2",
            &[r#"path { d: "M21 12a9 9 0 1 1-6.219-8.56" }"#],
        ),
        icon("Minus", &[r#"path { d: "M5 12h14" }"#]),
        icon(
            "MoreHorizontal",
            &[
                r#"circle { cx: "12", cy: "12", r: "1" }"#,
                r#"circle { cx: "19", cy: "12", r: "1" }"#,
                r#"circle { cx: "5", cy: "12", r: "1" }"#,
            ],
        ),
        icon(
            "OctagonX",
            &[
                r#"path { d: "m15 9-6 6" }"#,
                r#"path { d: "M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z" }"#,
                r#"path { d: "m9 9 6 6" }"#,
            ],
        ),
        icon(
            "PanelLeft",
            &[
                r#"rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }"#,
                r#"path { d: "M9 3v18" }"#,
            ],
        ),
        icon(
            "Plus",
            &[r#"path { d: "M5 12h14" }"#, r#"path { d: "M12 5v14" }"#],
        ),
        icon(
            "Save",
            &[
                r#"path { d: "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z" }"#,
                r#"path { d: "M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7" }"#,
                r#"path { d: "M7 3v4a1 1 0 0 0 1 1h7" }"#,
            ],
        ),
        icon(
            "Search",
            &[
                r#"path { d: "m21 21-4.34-4.34" }"#,
                r#"circle { cx: "11", cy: "11", r: "8" }"#,
            ],
        ),
        icon(
            "Star",
            &[
                r#"path { d: "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z" }"#,
            ],
        ),
        icon_rtl(
            "StarHalf",
            &[
                r#"path { d: "M12 18.338a2.1 2.1 0 0 0-.987.244L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16l2.309-4.679A.53.53 0 0 1 12 2" }"#,
            ],
        ),
        icon(
            "Terminal",
            &[r#"path { d: "M12 19h8" }"#, r#"path { d: "m4 17 6-6-6-6" }"#],
        ),
        icon(
            "TriangleAlert",
            &[
                r#"path { d: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" }"#,
                r#"path { d: "M12 9v4" }"#,
                r#"path { d: "M12 17h.01" }"#,
            ],
        ),
        icon(
            "Underline",
            &[
                r#"path { d: "M6 4v6a6 6 0 0 0 12 0V4" }"#,
                r#"line { x1: "4", x2: "20", y1: "20", y2: "20" }"#,
            ],
        ),
        icon(
            "X",
            &[r#"path { d: "M18 6 6 18" }"#, r#"path { d: "m6 6 12 12" }"#],
        ),
    ],
};

const TABLER_PACK: IconPackSpec = IconPackSpec {
    name: "tabler",
    display_name: "Tabler",
    view_box: "0 0 24 24",
    fill: "none",
    stroke: Some("currentColor"),
    stroke_width: Some("2"),
    stroke_linecap: Some("round"),
    stroke_linejoin: Some("round"),
    icons: &[
        icon(
            "ArrowDown",
            &[
                r#"path { d: "M12 5l0 14" }"#,
                r#"path { d: "M18 13l-6 6" }"#,
                r#"path { d: "M6 13l6 6" }"#,
            ],
        ),
        icon(
            "ArrowUpRight",
            &[
                r#"path { d: "M17 7l-10 10" }"#,
                r#"path { d: "M8 7l9 0l0 9" }"#,
            ],
        ),
        icon(
            "Bold",
            &[
                r#"path { d: "M7 5h6a3.5 3.5 0 0 1 0 7h-6z" }"#,
                r#"path { d: "M13 12h1a3.5 3.5 0 0 1 0 7h-7v-7" }"#,
            ],
        ),
        icon(
            "Bookmark",
            &[r#"path { d: "M18 7v14l-6 -4l-6 4v-14a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4z" }"#],
        ),
        icon(
            "Calendar",
            &[
                r#"path { d: "M4 7a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-12z" }"#,
                r#"path { d: "M16 3v4" }"#,
                r#"path { d: "M8 3v4" }"#,
                r#"path { d: "M4 11h16" }"#,
            ],
        ),
        icon("Check", &[r#"path { d: "M5 12l5 5l10 -10" }"#]),
        icon("ChevronDown", &[r#"path { d: "M6 9l6 6l6 -6" }"#]),
        icon("ChevronLeft", &[r#"path { d: "M15 6l-6 6l6 6" }"#]),
        icon("ChevronRight", &[r#"path { d: "M9 6l6 6l-6 6" }"#]),
        icon("ChevronUp", &[r#"path { d: "M6 15l6 -6l6 6" }"#]),
        icon(
            "ChevronsUpDown",
            &[
                r#"path { d: "M8 9l4 -4l4 4" }"#,
                r#"path { d: "M16 15l-4 4l-4 -4" }"#,
            ],
        ),
        icon(
            "Circle",
            &[r#"path { d: "M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0" }"#],
        ),
        icon(
            "CircleCheck",
            &[
                r#"path { d: "M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0" }"#,
                r#"path { d: "M9 12l2 2l4 -4" }"#,
            ],
        ),
        icon(
            "Globe",
            &[
                r#"path { d: "M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0" }"#,
                r#"path { d: "M3.6 9h16.8" }"#,
                r#"path { d: "M3.6 15h16.8" }"#,
                r#"path { d: "M11.5 3a17 17 0 0 0 0 18" }"#,
                r#"path { d: "M12.5 3a17 17 0 0 1 0 18" }"#,
            ],
        ),
        icon(
            "GripVertical",
            &[
                r#"path { d: "M9 5m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
                r#"path { d: "M9 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
                r#"path { d: "M9 19m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
                r#"path { d: "M15 5m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
                r#"path { d: "M15 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
                r#"path { d: "M15 19m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
            ],
        ),
        icon(
            "Info",
            &[
                r#"path { d: "M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0" }"#,
                r#"path { d: "M12 9h.01" }"#,
                r#"path { d: "M11 12h1v4h1" }"#,
            ],
        ),
        icon(
            "Italic",
            &[
                r#"path { d: "M11 5l6 0" }"#,
                r#"path { d: "M7 19l6 0" }"#,
                r#"path { d: "M14 5l-4 14" }"#,
            ],
        ),
        icon("Loader2", &[r#"path { d: "M12 3a9 9 0 1 0 9 9" }"#]),
        icon("Minus", &[r#"path { d: "M5 12l14 0" }"#]),
        icon(
            "MoreHorizontal",
            &[
                r#"path { d: "M5 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
                r#"path { d: "M12 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
                r#"path { d: "M19 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" }"#,
            ],
        ),
        icon(
            "OctagonX",
            &[
                r#"path { d: "M12.802 2.165l5.575 2.389c.48 .206 .863 .589 1.07 1.07l2.388 5.574c.22 .512 .22 1.092 0 1.604l-2.389 5.575c-.206 .48 -.589 .863 -1.07 1.07l-5.574 2.388c-.512 .22 -1.092 .22 -1.604 0l-5.575 -2.389a2.036 2.036 0 0 1 -1.07 -1.07l-2.388 -5.574a2.036 2.036 0 0 1 0 -1.604l2.389 -5.575c.206 -.48 .589 -.863 1.07 -1.07l5.574 -2.388a2.036 2.036 0 0 1 1.604 0z" }"#,
                r#"path { d: "M9 9l6 6" }"#,
                r#"path { d: "M15 9l-6 6" }"#,
            ],
        ),
        icon(
            "PanelLeft",
            &[
                r#"path { d: "M4 4m0 2a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2z" }"#,
                r#"path { d: "M9 4l0 16" }"#,
            ],
        ),
        icon(
            "Plus",
            &[r#"path { d: "M12 5l0 14" }"#, r#"path { d: "M5 12l14 0" }"#],
        ),
        icon(
            "Save",
            &[
                r#"path { d: "M6 4h10l4 4v10a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2" }"#,
                r#"path { d: "M12 14m-2 0a2 2 0 1 0 4 0a2 2 0 1 0 -4 0" }"#,
                r#"path { d: "M14 4l0 4l-6 0l0 -4" }"#,
            ],
        ),
        icon(
            "Search",
            &[
                r#"path { d: "M10 10m-7 0a7 7 0 1 0 14 0a7 7 0 1 0 -14 0" }"#,
                r#"path { d: "M21 21l-6 -6" }"#,
            ],
        ),
        icon(
            "Star",
            &[
                r#"path { d: "M12 17.75l-6.172 3.245l1.179 -6.873l-5 -4.867l6.9 -1l3.086 -6.253l3.086 6.253l6.9 1l-5 4.867l1.179 6.873z" }"#,
            ],
        ),
        icon_rtl(
            "StarHalf",
            &[
                r#"path { d: "M12 17.75l-6.172 3.245l1.179 -6.873l-5 -4.867l6.9 -1l3.086 -6.253z" }"#,
            ],
        ),
        icon(
            "Terminal",
            &[
                r#"path { d: "M5 7l5 5l-5 5" }"#,
                r#"path { d: "M12 19l7 0" }"#,
            ],
        ),
        icon(
            "TriangleAlert",
            &[
                r#"path { d: "M12 9v4" }"#,
                r#"path { d: "M10.363 3.591l-8.106 13.534a1.914 1.914 0 0 0 1.636 2.871h16.214a1.914 1.914 0 0 0 1.636 -2.87l-8.106 -13.536a1.914 1.914 0 0 0 -3.274 0z" }"#,
                r#"path { d: "M12 16h.01" }"#,
            ],
        ),
        icon(
            "Underline",
            &[
                r#"path { d: "M7 5v5a5 5 0 0 0 10 0v-5" }"#,
                r#"path { d: "M5 19h14" }"#,
            ],
        ),
        icon(
            "X",
            &[r#"path { d: "M18 6l-12 12" }"#, r#"path { d: "M6 6l12 12" }"#],
        ),
    ],
};

const HUGEICONS_PACK: IconPackSpec = IconPackSpec {
    name: "hugeicons",
    display_name: "Hugeicons",
    view_box: "0 0 24 24",
    fill: "none",
    stroke: Some("currentColor"),
    stroke_width: Some("1.5"),
    stroke_linecap: Some("round"),
    stroke_linejoin: Some("round"),
    icons: &[
        icon(
            "ArrowDown",
            &[
                r#"path { d: "M12 20V4" }"#,
                r#"path { d: "M17 15C17 15 13.3176 20 12 20C10.6824 20 7 15 7 15" }"#,
            ],
        ),
        icon(
            "ArrowUpRight",
            &[
                r#"path { d: "M17 7L6 18" }"#,
                r#"path { d: "M11 6.13151C11 6.13151 16.6335 5.65662 17.4885 6.51153C18.3434 7.36645 17.8684 13 17.8684 13" }"#,
            ],
        ),
        icon(
            "Bold",
            &[
                r#"path { d: "M5 6C5 4.58579 5 3.87868 5.43934 3.43934C5.87868 3 6.58579 3 8 3H12.5789C15.0206 3 17 5.01472 17 7.5C17 9.98528 15.0206 12 12.5789 12H5V6Z" }"#,
                r#"path { d: "M12.4286 12H13.6667C16.0599 12 18 14.0147 18 16.5C18 18.9853 16.0599 21 13.6667 21H8C6.58579 21 5.87868 21 5.43934 20.5607C5 20.1213 5 19.4142 5 18V12" }"#,
            ],
        ),
        icon(
            "Bookmark",
            &[
                r#"path { d: "M4 17.9808V9.70753C4 6.07416 4 4.25748 5.17157 3.12874C6.34315 2 8.22876 2 12 2C15.7712 2 17.6569 2 18.8284 3.12874C20 4.25748 20 6.07416 20 9.70753V17.9808C20 20.2867 20 21.4396 19.2272 21.8523C17.7305 22.6514 14.9232 19.9852 13.59 19.1824C12.8168 18.7168 12.4302 18.484 12 18.484C11.5698 18.484 11.1832 18.7168 10.41 19.1824C9.0768 19.9852 6.26947 22.6514 4.77285 21.8523C4 21.4396 4 20.2867 4 17.9808Z" }"#,
            ],
        ),
        icon(
            "Calendar",
            &[
                r#"path { d: "M16 2V6M8 2V6" }"#,
                r#"path { d: "M13 4H11C7.22876 4 5.34315 4 4.17157 5.17157C3 6.34315 3 8.22876 3 12V14C3 17.7712 3 19.6569 4.17157 20.8284C5.34315 22 7.22876 22 11 22H13C16.7712 22 18.6569 22 19.8284 20.8284C21 19.6569 21 17.7712 21 14V12C21 8.22876 21 6.34315 19.8284 5.17157C18.6569 4 16.7712 4 13 4Z" }"#,
                r#"path { d: "M3 10H21" }"#,
            ],
        ),
        icon(
            "Check",
            &[r#"path { d: "M5 14.5C5 14.5 6.5 14.5 8.5 18C8.5 18 14.0588 8.83333 19 7" }"#],
        ),
        icon(
            "ChevronDown",
            &[r#"path { d: "M18 9.00005C18 9.00005 13.5811 15 12 15C10.4188 15 6 9 6 9" }"#],
        ),
        icon(
            "ChevronLeft",
            &[r#"path { d: "M15 6C15 6 9.00001 10.4189 9 12C8.99999 13.5812 15 18 15 18" }"#],
        ),
        icon(
            "ChevronRight",
            &[r#"path { d: "M9.00005 6C9.00005 6 15 10.4189 15 12C15 13.5812 9 18 9 18" }"#],
        ),
        icon(
            "ChevronUp",
            &[r#"path { d: "M18 15C18 15 13.5811 9.00001 12 9C10.4188 8.99999 6 15 6 15" }"#],
        ),
        icon(
            "ChevronsUpDown",
            &[
                r#"path { d: "M18 14C18 14 13.5811 19 12 19C10.4188 19 6 14 6 14" }"#,
                r#"path { d: "M18 10C18 10 13.5811 5.00001 12 5C10.4188 4.99999 6 10 6 10" }"#,
            ],
        ),
        icon("Circle", &[r#"circle { cx: "12", cy: "12", r: "10" }"#]),
        icon(
            "CircleCheck",
            &[
                r#"circle { cx: "12", cy: "12", r: "10" }"#,
                r#"path { d: "M8 12.5L10.5 15L16 9.5" }"#,
            ],
        ),
        icon(
            "Globe",
            &[
                r#"circle { cx: "12", cy: "12", r: "10" }"#,
                r#"path { d: "M8 12C8 18 12 22 12 22C12 22 16 18 16 12C16 6 12 2 12 2C12 2 8 6 8 12Z" }"#,
                r#"path { d: "M21 15H3" }"#,
                r#"path { d: "M21 9H3" }"#,
            ],
        ),
        icon(
            "GripVertical",
            &[
                r#"circle { cx: "9", cy: "6", r: "1" }"#,
                r#"circle { cx: "9", cy: "12", r: "1" }"#,
                r#"circle { cx: "9", cy: "18", r: "1" }"#,
                r#"circle { cx: "15", cy: "6", r: "1" }"#,
                r#"circle { cx: "15", cy: "12", r: "1" }"#,
                r#"circle { cx: "15", cy: "18", r: "1" }"#,
            ],
        ),
        icon(
            "Info",
            &[
                r#"circle { cx: "12", cy: "12", r: "10" }"#,
                r#"path { d: "M12 16V11.5" }"#,
                r#"path { d: "M12 8.01172V8.00172" }"#,
            ],
        ),
        icon(
            "Italic",
            &[
                r#"path { d: "M12 4H19" }"#,
                r#"path { d: "M8 20L16 4" }"#,
                r#"path { d: "M5 20H12" }"#,
            ],
        ),
        icon(
            "Loader2",
            &[r#"path { d: "M12 3C16.9706 3 21 7.02944 21 12C21 16.9706 16.9706 21 12 21C7.02944 21 3 16.9706 3 12" }"#],
        ),
        icon("Minus", &[r#"path { d: "M20 12L4 12" }"#]),
        icon(
            "MoreHorizontal",
            &[
                r#"circle { cx: "5", cy: "12", r: "1.25" }"#,
                r#"circle { cx: "12", cy: "12", r: "1.25" }"#,
                r#"circle { cx: "19", cy: "12", r: "1.25" }"#,
            ],
        ),
        icon(
            "OctagonX",
            &[
                r#"path { d: "M7.86 2H16.14L22 7.86V16.14L16.14 22H7.86L2 16.14V7.86L7.86 2Z" }"#,
                r#"path { d: "M15 9L9 15M9 9L15 15" }"#,
            ],
        ),
        icon(
            "PanelLeft",
            &[
                r#"rect { x: "2", y: "3", width: "20", height: "18", rx: "3" }"#,
                r#"path { d: "M9 3V21" }"#,
            ],
        ),
        icon(
            "Plus",
            &[r#"path { d: "M12 4V20" }"#, r#"path { d: "M4 12H20" }"#],
        ),
        icon(
            "Save",
            &[
                r#"path { d: "M16.25 21V16C16.25 14.8954 15.3546 14 14.25 14H9.75C8.64543 14 7.75 14.8954 7.75 16V21" }"#,
                r#"path { d: "M16 3V6.5C16 7.32843 15.3284 8 14.5 8H9.5C8.67157 8 8 7.32843 8 6.5V3" }"#,
                r#"path { d: "M3 12V7.5C3 5.01472 5.01472 3 7.5 3H15.1716C15.702 3 16.2107 3.21071 16.5858 3.58579L20.4142 7.41421C20.7893 7.78929 21 8.29799 21 8.82843V16.5C21 18.9853 18.9853 21 16.5 21H7.5C5.01472 21 3 18.9853 3 16.5V12Z" }"#,
            ],
        ),
        icon(
            "Search",
            &[
                r#"path { d: "M17.5 17.5L22 22" }"#,
                r#"path { d: "M20 11C20 6.02944 15.9706 2 11 2C6.02944 2 2 6.02944 2 11C2 15.9706 6.02944 20 11 20C15.9706 20 20 15.9706 20 11Z" }"#,
            ],
        ),
        icon(
            "Star",
            &[
                r#"path { d: "M13.7276 3.44418L15.4874 6.99288C15.7274 7.48687 16.3673 7.9607 16.9073 8.05143L20.0969 8.58575C22.1367 8.92853 22.6167 10.4206 21.1468 11.8925L18.6671 14.3927C18.2471 14.8161 18.0172 15.6327 18.1471 16.2175L18.8571 19.3125C19.417 21.7623 18.1271 22.71 15.9774 21.4296L12.9877 19.6452C12.4478 19.3226 11.5579 19.3226 11.0079 19.6452L8.01827 21.4296C5.8785 22.71 4.57865 21.7522 5.13859 19.3125L5.84851 16.2175C5.97849 15.6327 5.74852 14.8161 5.32856 14.3927L2.84884 11.8925C1.389 10.4206 1.85895 8.92853 3.89872 8.58575L7.08837 8.05143C7.61831 7.9607 8.25824 7.48687 8.49821 6.99288L10.258 3.44418C11.2179 1.51861 12.7777 1.51861 13.7276 3.44418Z" }"#,
            ],
        ),
        icon_rtl(
            "StarHalf",
            &[
                r#"path { d: "M12 2L9.19 8.63L2 9.24L7.46 13.97L5.82 21L12 17.27V2Z" }"#,
            ],
        ),
        icon(
            "Terminal",
            &[r#"path { d: "M4 17L10 11L4 5" }"#, r#"path { d: "M12 19H20" }"#],
        ),
        icon(
            "TriangleAlert",
            &[
                r#"path { d: "M5.32171 9.6829C7.73539 5.41196 8.94222 3.27648 10.5983 2.72678C11.5093 2.42437 12.4907 2.42437 13.4017 2.72678C15.0578 3.27648 16.2646 5.41196 18.6783 9.6829C21.092 13.9538 22.2988 16.0893 21.9368 17.8293C21.7376 18.7866 21.2469 19.6548 20.535 20.3097C19.241 21.5 16.8274 21.5 12 21.5C7.17265 21.5 4.75897 21.5 3.46496 20.3097C2.75308 19.6548 2.26239 18.7866 2.06322 17.8293C1.70119 16.0893 2.90803 13.9538 5.32171 9.6829Z" }"#,
                r#"path { d: "M12 16.5V16.51" }"#,
                r#"path { d: "M12 9.5V13.5" }"#,
            ],
        ),
        icon(
            "Underline",
            &[
                r#"path { d: "M5.5 3V10.5C5.5 14.0899 8.41015 17 12 17C15.5899 17 18.5 14.0899 18.5 10.5V3" }"#,
                r#"path { d: "M3 21H21" }"#,
            ],
        ),
        icon("X", &[r#"path { d: "M19 5L5 19M5 5L19 19" }"#]),
    ],
};

const PHOSPHOR_PACK: IconPackSpec = IconPackSpec {
    name: "phosphor",
    display_name: "Phosphor",
    view_box: "0 0 256 256",
    fill: "none",
    stroke: Some("currentColor"),
    stroke_width: Some("16"),
    stroke_linecap: Some("round"),
    stroke_linejoin: Some("round"),
    icons: &[
        icon(
            "ArrowDown",
            &[
                r#"path { d: "M128 40V216" }"#,
                r#"path { d: "M56 144L128 216L200 144" }"#,
            ],
        ),
        icon(
            "ArrowUpRight",
            &[
                r#"path { d: "M64 192L192 64" }"#,
                r#"path { d: "M88 64H192V168" }"#,
            ],
        ),
        icon(
            "Bold",
            &[r#"path { d: "M80 120H148A36 36 0 0 0 148 48H80V200H156A40 40 0 0 0 156 120" }"#],
        ),
        icon(
            "Bookmark",
            &[r#"path { d: "M192 224L128 184L64 224V48A8 8 0 0 1 72 40H184A8 8 0 0 1 192 48Z" }"#],
        ),
        icon(
            "Calendar",
            &[
                r#"rect { x: "40", y: "40", width: "176", height: "176", rx: "8" }"#,
                r#"path { d: "M176 24V56" }"#,
                r#"path { d: "M80 24V56" }"#,
                r#"path { d: "M40 88H216" }"#,
            ],
        ),
        icon("Check", &[r#"path { d: "M40 144L96 200L224 72" }"#]),
        icon("ChevronDown", &[r#"path { d: "M208 96L128 176L48 96" }"#]),
        icon("ChevronLeft", &[r#"path { d: "M160 208L80 128L160 48" }"#]),
        icon("ChevronRight", &[r#"path { d: "M96 48L176 128L96 208" }"#]),
        icon("ChevronUp", &[r#"path { d: "M48 160L128 80L208 160" }"#]),
        icon(
            "ChevronsUpDown",
            &[
                r#"path { d: "M80 176L128 224L176 176" }"#,
                r#"path { d: "M80 80L128 32L176 80" }"#,
            ],
        ),
        icon("Circle", &[r#"circle { cx: "128", cy: "128", r: "96" }"#]),
        icon(
            "CircleCheck",
            &[
                r#"circle { cx: "128", cy: "128", r: "96" }"#,
                r#"path { d: "M88 136L112 160L168 104" }"#,
            ],
        ),
        icon(
            "Globe",
            &[
                r#"circle { cx: "128", cy: "128", r: "96" }"#,
                r#"path { d: "M37.46 96H218.54" }"#,
                r#"path { d: "M37.46 160H218.54" }"#,
                r#"ellipse { cx: "128", cy: "128", rx: "40", ry: "93.42" }"#,
            ],
        ),
        icon(
            "GripVertical",
            &[
                r#"circle { cx: "92", cy: "60", r: "12" }"#,
                r#"circle { cx: "92", cy: "128", r: "12" }"#,
                r#"circle { cx: "92", cy: "196", r: "12" }"#,
                r#"circle { cx: "164", cy: "60", r: "12" }"#,
                r#"circle { cx: "164", cy: "128", r: "12" }"#,
                r#"circle { cx: "164", cy: "196", r: "12" }"#,
            ],
        ),
        icon(
            "Info",
            &[
                r#"circle { cx: "128", cy: "128", r: "96" }"#,
                r#"path { d: "M120 120H128V176H136" }"#,
                r#"circle { cx: "126", cy: "84", r: "12" }"#,
            ],
        ),
        icon(
            "Italic",
            &[
                r#"path { d: "M152 56L104 200" }"#,
                r#"path { d: "M64 200H144" }"#,
                r#"path { d: "M112 56H192" }"#,
            ],
        ),
        icon(
            "Loader2",
            &[r#"path { d: "M168 40A96 96 0 1 1 88 40" }"#],
        ),
        icon("Minus", &[r#"path { d: "M40 128H216" }"#]),
        icon(
            "MoreHorizontal",
            &[
                r#"circle { cx: "60", cy: "128", r: "12" }"#,
                r#"circle { cx: "128", cy: "128", r: "12" }"#,
                r#"circle { cx: "196", cy: "128", r: "12" }"#,
            ],
        ),
        icon(
            "OctagonX",
            &[
                r#"path { d: "M84 32H172L224 84V172L172 224H84L32 172V84L84 32Z" }"#,
                r#"path { d: "M160 96L96 160" }"#,
                r#"path { d: "M96 96L160 160" }"#,
            ],
        ),
        icon(
            "PanelLeft",
            &[
                r#"rect { x: "32", y: "48", width: "192", height: "160", rx: "8" }"#,
                r#"path { d: "M88 48V208" }"#,
            ],
        ),
        icon(
            "Plus",
            &[r#"path { d: "M40 128H216" }"#, r#"path { d: "M128 40V216" }"#],
        ),
        icon(
            "Save",
            &[
                r#"path { d: "M216 91.31V208A8 8 0 0 1 208 216H48A8 8 0 0 1 40 208V48A8 8 0 0 1 48 40H164.69A8 8 0 0 1 170.34 42.34L213.66 85.66A8 8 0 0 1 216 91.31Z" }"#,
                r#"path { d: "M80 216V152A8 8 0 0 1 88 144H168A8 8 0 0 1 176 152V216" }"#,
                r#"path { d: "M152 72H96" }"#,
            ],
        ),
        icon(
            "Search",
            &[
                r#"circle { cx: "112", cy: "112", r: "80" }"#,
                r#"path { d: "M168.57 168.57L224 224" }"#,
            ],
        ),
        icon(
            "Star",
            &[
                r#"path { d: "M128 24L159 88L230 98L178 148L191 218L128 184L65 218L78 148L26 98L97 88L128 24Z" }"#,
            ],
        ),
        icon_rtl(
            "StarHalf",
            &[
                r#"path { d: "M128 184L65 218L78 148L26 98L97 88L128 24V184Z" }"#,
            ],
        ),
        icon(
            "Terminal",
            &[
                r#"path { d: "M40 64L112 128L40 192" }"#,
                r#"path { d: "M120 192H216" }"#,
            ],
        ),
        icon(
            "TriangleAlert",
            &[
                r#"path { d: "M128 104V144" }"#,
                r#"path { d: "M114.15 39.88L26.17 192A16 16 0 0 0 40 216H216A16 16 0 0 0 229.83 192L141.85 39.88A16 16 0 0 0 114.15 39.88Z" }"#,
                r#"circle { cx: "128", cy: "180", r: "12" }"#,
            ],
        ),
        icon(
            "Underline",
            &[
                r#"path { d: "M64 224H192" }"#,
                r#"path { d: "M184 56V120A56 56 0 0 1 72 120V56" }"#,
            ],
        ),
        icon(
            "X",
            &[
                r#"path { d: "M200 56L56 200" }"#,
                r#"path { d: "M200 200L56 56" }"#,
            ],
        ),
    ],
};

const REMIXICON_PACK: IconPackSpec = IconPackSpec {
    name: "remixicon",
    display_name: "Remix Icon",
    view_box: "0 0 24 24",
    fill: "currentColor",
    stroke: None,
    stroke_width: None,
    stroke_linecap: None,
    stroke_linejoin: None,
    icons: &[
        icon(
            "ArrowDown",
            &[
                r#"path { d: "M13.0001 16.1716L18.3641 10.8076L19.7783 12.2218L12.0001 20L4.22192 12.2218L5.63614 10.8076L11.0001 16.1716V4H13.0001V16.1716Z" }"#,
            ],
        ),
        icon(
            "ArrowUpRight",
            &[
                r#"path { d: "M16.0037 9.41421L7.39712 18.0208L5.98291 16.6066L14.5895 8H7.00373V6H18.0037V17H16.0037V9.41421Z" }"#,
            ],
        ),
        icon(
            "Bold",
            &[
                r#"path { d: "M8 11H12.5C13.8807 11 15 9.88071 15 8.5C15 7.11929 13.8807 6 12.5 6H8V11ZM18 15.5C18 17.9853 15.9853 20 13.5 20H6V4H12.5C14.9853 4 17 6.01472 17 8.5C17 9.70431 16.5269 10.7981 15.7564 11.6058C17.0979 12.3847 18 13.837 18 15.5ZM8 13V18H13.5C14.8807 18 16 16.8807 16 15.5C16 14.1193 14.8807 13 13.5 13H8Z" }"#,
            ],
        ),
        icon(
            "Bookmark",
            &[
                r#"path { d: "M5 2H19C19.5523 2 20 2.44772 20 3V22.1433C20 22.4194 19.7761 22.6434 19.5 22.6434C19.4061 22.6434 19.314 22.6168 19.2344 22.5669L12 18.0313L4.76559 22.5669C4.53163 22.7136 4.22306 22.6429 4.07637 22.4089C4.02647 22.3293 4 22.2373 4 22.1433V3C4 2.44772 4.44772 2 5 2ZM18 4H6V19.4324L12 15.6707L18 19.4324V4Z" }"#,
            ],
        ),
        icon(
            "Calendar",
            &[
                r#"path { d: "M9 1V3H15V1H17V3H21C21.5523 3 22 3.44772 22 4V20C22 20.5523 21.5523 21 21 21H3C2.44772 21 2 20.5523 2 20V4C2 3.44772 2.44772 3 3 3H7V1H9ZM20 11H4V19H20V11ZM7 5H4V9H20V5H17V7H15V5H9V7H7V5Z" }"#,
            ],
        ),
        icon(
            "Check",
            &[
                r#"path { d: "M9.9997 15.1709L19.1921 5.97852L20.6063 7.39273L9.9997 17.9993L3.63574 11.6354L5.04996 10.2212L9.9997 15.1709Z" }"#,
            ],
        ),
        icon(
            "ChevronDown",
            &[
                r#"path { d: "M11.9999 13.1714L16.9497 8.22168L18.3639 9.63589L11.9999 15.9999L5.63599 9.63589L7.0502 8.22168L11.9999 13.1714Z" }"#,
            ],
        ),
        icon(
            "ChevronLeft",
            &[
                r#"path { d: "M10.8284 12.0007L15.7782 16.9504L14.364 18.3646L8 12.0007L14.364 5.63672L15.7782 7.05093L10.8284 12.0007Z" }"#,
            ],
        ),
        icon(
            "ChevronRight",
            &[
                r#"path { d: "M13.1717 12.0007L8.22192 7.05093L9.63614 5.63672L16.0001 12.0007L9.63614 18.3646L8.22192 16.9504L13.1717 12.0007Z" }"#,
            ],
        ),
        icon(
            "ChevronUp",
            &[
                r#"path { d: "M11.9999 10.8284L7.0502 15.7782L5.63599 14.364L11.9999 8L18.3639 14.364L16.9497 15.7782L11.9999 10.8284Z" }"#,
            ],
        ),
        icon(
            "ChevronsUpDown",
            &[
                r#"path { d: "M12 5.83L15.17 9L16.58 7.59L12 3L7.41 7.59L8.83 9L12 5.83ZM12 18.17L8.83 15L7.42 16.41L12 21L16.59 16.41L15.17 15L12 18.17Z" }"#,
            ],
        ),
        icon(
            "Circle",
            &[
                r#"path { d: "M12 22C6.47715 22 2 17.5228 2 12C2 6.47715 6.47715 2 12 2C17.5228 2 22 6.47715 22 12C22 17.5228 17.5228 22 12 22ZM12 20C16.4183 20 20 16.4183 20 12C20 7.58172 16.4183 4 12 4C7.58172 4 4 7.58172 4 12C4 16.4183 7.58172 20 12 20Z" }"#,
            ],
        ),
        icon(
            "CircleCheck",
            &[
                r#"path { d: "M12 22C6.47715 22 2 17.5228 2 12C2 6.47715 6.47715 2 12 2C17.5228 2 22 6.47715 22 12C22 17.5228 17.5228 22 12 22ZM12 20C16.4183 20 20 16.4183 20 12C20 7.58172 16.4183 4 12 4C7.58172 4 4 7.58172 4 12C4 16.4183 7.58172 20 12 20ZM11.0026 16L6.75999 11.7574L8.17421 10.3431L11.0026 13.1716L16.6595 7.51472L18.0737 8.92893L11.0026 16Z" }"#,
            ],
        ),
        icon(
            "Globe",
            &[
                r#"path { d: "M12 22C6.47715 22 2 17.5228 2 12C2 6.47715 6.47715 2 12 2C17.5228 2 22 6.47715 22 12C22 17.5228 17.5228 22 12 22ZM9.71002 19.6674C8.74743 17.6259 8.15732 15.3742 8.02731 13H4.06189C4.458 16.1765 6.71639 18.7747 9.71002 19.6674ZM10.0307 13C10.1811 15.4388 10.8778 17.7297 12 19.752C13.1222 17.7297 13.8189 15.4388 13.9693 13H10.0307ZM19.9381 13H15.9727C15.8427 15.3742 15.2526 17.6259 14.29 19.6674C17.2836 18.7747 19.542 16.1765 19.9381 13ZM4.06189 11H8.02731C8.15732 8.62577 8.74743 6.37407 9.71002 4.33256C6.71639 5.22533 4.458 7.8235 4.06189 11ZM10.0307 11H13.9693C13.8189 8.56122 13.1222 6.27025 12 4.24799C10.8778 6.27025 10.1811 8.56122 10.0307 11ZM14.29 4.33256C15.2526 6.37407 15.8427 8.62577 15.9727 11H19.9381C19.542 7.8235 17.2836 5.22533 14.29 4.33256Z" }"#,
            ],
        ),
        icon(
            "GripVertical",
            &[
                r#"path { d: "M8.5 7C9.32843 7 10 6.32843 10 5.5C10 4.67157 9.32843 4 8.5 4C7.67157 4 7 4.67157 7 5.5C7 6.32843 7.67157 7 8.5 7ZM8.5 13.5C9.32843 13.5 10 12.8284 10 12C10 11.1716 9.32843 10.5 8.5 10.5C7.67157 10.5 7 11.1716 7 12C7 12.8284 7.67157 13.5 8.5 13.5ZM10 18.5C10 19.3284 9.32843 20 8.5 20C7.67157 20 7 19.3284 7 18.5C7 17.6716 7.67157 17 8.5 17C9.32843 17 10 17.6716 10 18.5ZM15.5 7C16.3284 7 17 6.32843 17 5.5C17 4.67157 16.3284 4 15.5 4C14.6716 4 14 4.67157 14 5.5C14 6.32843 14.6716 7 15.5 7ZM17 12C17 12.8284 16.3284 13.5 15.5 13.5C14.6716 13.5 14 12.8284 14 12C14 11.1716 14.6716 10.5 15.5 10.5C16.3284 10.5 17 11.1716 17 12ZM15.5 20C16.3284 20 17 19.3284 17 18.5C17 17.6716 16.3284 17 15.5 17C14.6716 17 14 17.6716 14 18.5C14 19.3284 14.6716 20 15.5 20Z" }"#,
            ],
        ),
        icon(
            "Info",
            &[
                r#"path { d: "M12 22C6.47715 22 2 17.5228 2 12C2 6.47715 6.47715 2 12 2C17.5228 2 22 6.47715 22 12C22 17.5228 17.5228 22 12 22ZM12 20C16.4183 20 20 16.4183 20 12C20 7.58172 16.4183 4 12 4C7.58172 4 4 7.58172 4 12C4 16.4183 7.58172 20 12 20ZM11 7H13V9H11V7ZM11 11H13V17H11V11Z" }"#,
            ],
        ),
        icon(
            "Italic",
            &[
                r#"path { d: "M15 20H7V18H9.92661L12.0425 6H9V4H17V6H14.0734L11.9575 18H15V20Z" }"#,
            ],
        ),
        icon(
            "Loader2",
            &[
                r#"path { d: "M18.364 5.63604L16.9497 7.05025C15.683 5.7835 13.933 5 12 5C8.13401 5 5 8.13401 5 12C5 15.866 8.13401 19 12 19C15.866 19 19 15.866 19 12H21C21 16.9706 16.9706 21 12 21C7.02944 21 3 16.9706 3 12C3 7.02944 7.02944 3 12 3C14.4853 3 16.7353 4.00736 18.364 5.63604Z" }"#,
            ],
        ),
        icon("Minus", &[r#"path { d: "M5 11V13H19V11H5Z" }"#]),
        icon(
            "MoreHorizontal",
            &[
                r#"path { d: "M5 10C3.9 10 3 10.9 3 12C3 13.1 3.9 14 5 14C6.1 14 7 13.1 7 12C7 10.9 6.1 10 5 10ZM19 10C17.9 10 17 10.9 17 12C17 13.1 17.9 14 19 14C20.1 14 21 13.1 21 12C21 10.9 20.1 10 19 10ZM12 10C10.9 10 10 10.9 10 12C10 13.1 10.9 14 12 14C13.1 14 14 13.1 14 12C14 10.9 13.1 10 12 10Z" }"#,
            ],
        ),
        icon(
            "OctagonX",
            &[
                r#"path { d: "M15.936 2.5L21.5 8.066V15.936L15.934 21.5H8.064L2.5 15.934V8.064L8.066 2.5H15.936ZM15.107 4.5H8.893L4.5 8.893V15.107L8.893 19.5H15.107L19.5 15.107V8.893L15.107 4.5ZM12 10.586L14.828 7.757L16.243 9.172L13.414 12L16.243 14.828L14.828 16.243L12 13.414L9.172 16.243L7.757 14.828L10.586 12L7.757 9.172L9.172 7.757L12 10.586Z" }"#,
            ],
        ),
        icon(
            "PanelLeft",
            &[
                r#"path { d: "M3 3H21C21.5523 3 22 3.44772 22 4V20C22 20.5523 21.5523 21 21 21H3C2.44772 21 2 20.5523 2 20V4C2 3.44772 2.44772 3 3 3ZM8 5H4V19H8V5ZM10 5V19H20V5H10Z" }"#,
            ],
        ),
        icon(
            "Plus",
            &[
                r#"path { d: "M11 11V5H13V11H19V13H13V19H11V13H5V11H11Z" }"#,
            ],
        ),
        icon(
            "Save",
            &[
                r#"path { d: "M7 19V13H17V19H19V7.82843L16.1716 5H5V19H7ZM4 3H17L21 7V20C21 20.5523 20.5523 21 20 21H4C3.44772 21 3 20.5523 3 20V4C3 3.44772 3.44772 3 4 3ZM9 15V19H15V15H9Z" }"#,
            ],
        ),
        icon(
            "Search",
            &[
                r#"path { d: "M18.031 16.6168L22.3137 20.8995L20.8995 22.3137L16.6168 18.031C15.0769 19.263 13.124 20 11 20C6.032 20 2 15.968 2 11C2 6.032 6.032 2 11 2C15.968 2 20 6.032 20 11C20 13.124 19.263 15.0769 18.031 16.6168ZM16.0247 15.8748C17.2475 14.6146 18 12.8956 18 11C18 7.1325 14.8675 4 11 4C7.1325 4 4 7.1325 4 11C4 14.8675 7.1325 18 11 18C12.8956 18 14.6146 17.2475 15.8748 16.0247L16.0247 15.8748Z" }"#,
            ],
        ),
        icon(
            "Star",
            &[
                r#"path { d: "M12.0006 18.26L4.94715 22.2082L6.52248 14.2799L0.587891 8.7918L8.61493 7.84006L12.0006 0.5L15.3862 7.84006L23.4132 8.7918L17.4787 14.2799L19.054 22.2082L12.0006 18.26ZM12.0006 15.968L16.2473 18.3451L15.2988 13.5717L18.8719 10.2674L14.039 9.69434L12.0006 5.27502L9.96214 9.69434L5.12921 10.2674L8.70231 13.5717L7.75383 18.3451L12.0006 15.968Z" }"#,
            ],
        ),
        icon_rtl(
            "StarHalf",
            &[
                r#"path { d: "M12.0006 15.968L16.2473 18.3451L15.2988 13.5717L18.8719 10.2674L14.039 9.69434L12.0006 5.27502V15.968ZM12.0006 18.26L4.94715 22.2082L6.52248 14.2799L0.587891 8.7918L8.61493 7.84006L12.0006 0.5L15.3862 7.84006L23.4132 8.7918L17.4787 14.2799L19.054 22.2082L12.0006 18.26Z" }"#,
            ],
        ),
        icon(
            "Terminal",
            &[
                r#"path { d: "M10.9999 12L3.92886 19.0711L2.51465 17.6569L8.1715 12L2.51465 6.34317L3.92886 4.92896L10.9999 12ZM10.9999 19H20.9999V21H10.9999V19Z" }"#,
            ],
        ),
        icon(
            "TriangleAlert",
            &[
                r#"path { d: "M12.8659 3.00017L22.3922 19.5002C22.6684 19.9785 22.5045 20.5901 22.0262 20.8662C21.8742 20.954 21.7017 21.0002 21.5262 21.0002H2.47363C1.92135 21.0002 1.47363 20.5525 1.47363 20.0002C1.47363 19.8246 1.51984 19.6522 1.60761 19.5002L11.1339 3.00017C11.41 2.52187 12.0216 2.358 12.4999 2.63414C12.6519 2.72191 12.7782 2.84815 12.8659 3.00017ZM4.20568 19.0002H19.7941L11.9999 5.50017L4.20568 19.0002ZM10.9999 16.0002H12.9999V18.0002H10.9999V16.0002ZM10.9999 9.00017H12.9999V14.0002H10.9999V9.00017Z" }"#,
            ],
        ),
        icon(
            "Underline",
            &[
                r#"path { d: "M8 3V12C8 14.2091 9.79086 16 12 16C14.2091 16 16 14.2091 16 12V3H18V12C18 15.3137 15.3137 18 12 18C8.68629 18 6 15.3137 6 12V3H8ZM4 20H20V22H4V20Z" }"#,
            ],
        ),
        icon(
            "X",
            &[
                r#"path { d: "M11.9997 10.5865L16.9495 5.63672L18.3637 7.05093L13.4139 12.0007L18.3637 16.9504L16.9495 18.3646L11.9997 13.4149L7.04996 18.3646L5.63574 16.9504L10.5855 12.0007L5.63574 7.05093L7.04996 5.63672L11.9997 10.5865Z" }"#,
            ],
        ),
    ],
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use shadcn_dioxus_schema::RegistryItemType;

    use super::*;

    const SAMPLE_ICONS_RS: &str = r#"
use dioxus::prelude::*;
use crate::shared::cn_utils::cn2;

#[derive(Props, Clone, PartialEq, Default)]
pub struct IconProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}
"#;

    #[test]
    fn icon_component_names_match_registry_icons_rs_exports_1_to_1() {
        let registry_icons_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../registry/src/icons.rs");
        if !registry_icons_path.is_file() {
            // Skip cleanly when packaged outside the monorepo workspace.
            return;
        }

        let src = fs::read_to_string(&registry_icons_path)
            .expect("failed to read crates/registry/src/icons.rs");
        let parsed = syn::parse_file(&src).expect("crates/registry/src/icons.rs must parse");

        let mut registry_exports = BTreeSet::new();
        for item in parsed.items {
            if let syn::Item::Fn(func) = item
                && matches!(func.vis, syn::Visibility::Public(_))
            {
                registry_exports.insert(func.sig.ident.to_string());
            }
        }

        let cli_names: BTreeSet<String> = ICON_COMPONENT_NAMES
            .iter()
            .map(|s| (*s).to_string())
            .collect();

        assert_eq!(
            cli_names, registry_exports,
            "ICON_COMPONENT_NAMES must match crates/registry/src/icons.rs pub fn exports 1:1"
        );
        assert_eq!(ICON_COMPONENT_NAMES.len(), 31);
    }

    #[test]
    fn all_five_packs_generate_valid_rust_with_all_31_components_dual_host_shrink_0_and_rtl_flip() {
        assert_eq!(ICON_COMPONENT_NAMES.len(), 31);
        assert!(is_icons_module_source(SAMPLE_ICONS_RS));
        assert!(!is_icons_module_source("pub fn not_icons() {}"));

        let mut generated_outputs = BTreeSet::new();

        for &pack in ICON_LIBRARIES {
            let output = transform_icons_module(SAMPLE_ICONS_RS, pack)
                .unwrap_or_else(|e| panic!("failed to generate icons for `{pack}`: {e}"));

            // Must parse cleanly as valid Rust
            syn::parse_file(&output)
                .unwrap_or_else(|e| panic!("generated `{pack}` icons.rs failed syn parse: {e}"));

            // Pack marker detection
            assert_eq!(detect_icon_library(&output), Some(pack));
            assert!(is_icons_module_source(&output));

            // Custom alias import preserved & zero shadcn_core import
            assert!(output.contains("use crate::shared::cn_utils::cn2;"));
            assert!(output.contains("pub struct IconProps"));
            assert!(!output.contains("shadcn_core"));

            // Dual-host sizing contract: `"shrink-0"`, NOT `"size-4 shrink-0"`
            assert!(
                output.contains(r#"cn2("shrink-0", props.class.as_deref())"#),
                "pack `{pack}` must use dual-host \"shrink-0\""
            );
            assert!(
                !output.contains("size-4 shrink-0"),
                "pack `{pack}` must not hardcode \"size-4 shrink-0\""
            );

            // RTL-flip deduplication for `StarHalf` (matching crates/core/src/icons.rs)
            assert!(
                output.contains(r#"t == "cn-rtl-flip""#),
                "pack `{pack}` must check for existing cn-rtl-flip token"
            );
            assert!(
                output.contains(r#""shrink-0 cn-rtl-flip""#),
                "pack `{pack}` must emit \"shrink-0 cn-rtl-flip\" for rtl_flip icons"
            );

            // All 31 components exported
            for &component in ICON_COMPONENT_NAMES {
                let sig = format!("pub fn {component}(props: IconProps) -> Element");
                assert!(
                    output.contains(&sig),
                    "pack `{pack}` missing component signature `{sig}`"
                );
            }

            // Pack-specific SVG attribute checks
            match pack {
                "lucide" | "tabler" => {
                    assert!(output.contains("view_box: \"0 0 24 24\""));
                    assert!(output.contains("stroke_width: \"2\""));
                }
                "hugeicons" => {
                    assert!(output.contains("view_box: \"0 0 24 24\""));
                    assert!(output.contains("stroke_width: \"1.5\""));
                }
                "phosphor" => {
                    assert!(output.contains("view_box: \"0 0 256 256\""));
                    assert!(output.contains("stroke_width: \"16\""));
                }
                "remixicon" => {
                    assert!(output.contains("view_box: \"0 0 24 24\""));
                    assert!(output.contains("fill: \"currentColor\""));
                    assert!(!output.contains("stroke_width:"));
                }
                _ => unreachable!(),
            }

            generated_outputs.insert(output);
        }

        // All 5 packs must be distinct
        assert_eq!(generated_outputs.len(), 5);

        // Unknown pack rejected
        assert!(transform_icons_module(SAMPLE_ICONS_RS, "fontawesome").is_err());
    }

    #[test]
    fn non_lucide_pack_omits_shadcn_core_unless_required_by_other_item() {
        let mut icons_item = RegistryItem::new("icons", RegistryItemType::RegistryComponent);
        icons_item.dependencies = Some(vec!["shadcn-core@0.1".to_string(), "tw_merge@0.1".to_string()]);

        let mut button_item = RegistryItem::new("button", RegistryItemType::RegistryUi);
        button_item.dependencies = Some(vec!["monoxus@0.4.2".to_string()]);

        let flat_deps = vec![
            "shadcn-core@0.1".to_string(),
            "tw_merge@0.1".to_string(),
            "monoxus@0.4.2".to_string(),
        ];

        // Non-lucide (`tabler`) omits `shadcn-core` when only `icons` depends on it.
        let filtered_tabler = filter_icon_pack_dependencies(
            Some("tabler"),
            &[icons_item.clone(), button_item.clone()],
            &flat_deps,
        );
        assert_eq!(
            filtered_tabler,
            vec!["tw_merge@0.1".to_string(), "monoxus@0.4.2".to_string()]
        );

        // Lucide keeps `shadcn-core`.
        let filtered_lucide = filter_icon_pack_dependencies(
            Some("lucide"),
            &[icons_item.clone(), button_item.clone()],
            &flat_deps,
        );
        assert_eq!(filtered_lucide, flat_deps);

        // Non-lucide keeps `shadcn-core` when another item also requires it.
        let mut theme_item = RegistryItem::new("theme-helper", RegistryItemType::RegistryLib);
        theme_item.dependencies = Some(vec!["shadcn-core@0.1".to_string()]);
        let filtered_shared = filter_icon_pack_dependencies(
            Some("phosphor"),
            &[icons_item, button_item, theme_item],
            &flat_deps,
        );
        assert_eq!(filtered_shared, flat_deps);
    }
}
