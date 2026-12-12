//! Authentic Lucide v1.14.0 SVG icons rendered as pure Dioxus RSX components,
//! backed by canonical `#![no_std]` vector descriptors in [`shadcn_core::icons`].
//!
//! # Attribution & License
//!
//! SVG path and shape geometries in this module are sourced from Lucide v1.14.0
//! (commit `56e49f12166312f04af4cfd862621c93cf583979`), licensed under the ISC
//! License (MIT-compatible).
//!
//! # Dual-Host Sizing Contract
//!
//! Every `<svg>` omits hardcoded `width` and `height` HTML attributes and applies
//! default Tailwind utility class `"shrink-0"` merged with `props.class`
//! via [`crate::utils::cn2`]. This ensures predictable sizing across both Web
//! browsers and Blitz (`usvg`) native rendering.

use dioxus::prelude::*;
use shadcn_core::icons::{self as core_icons, SvgIconSpec, SvgShape};

use crate::utils::cn2;

/// Shared properties for all Lucide icon components.
#[derive(Props, Clone, PartialEq, Default)]
pub struct IconProps {
    /// Additional CSS classes merged with `"shrink-0"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML/SVG attributes forwarded onto the root `<svg>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn render_svg_shape(shape: &SvgShape) -> Element {
    match *shape {
        SvgShape::Path { d } => rsx! { path { d } },
        SvgShape::Circle { cx, cy, r } => rsx! { circle { cx, cy, r } },
        SvgShape::Rect {
            width,
            height,
            x,
            y,
            rx,
            ry,
        } => rsx! { rect { width, height, x, y, rx, ry } },
        SvgShape::Line { x1, x2, y1, y2 } => rsx! { line { x1, x2, y1, y2 } },
        SvgShape::Polyline { points } => rsx! { polyline { points } },
        SvgShape::Polygon { points } => rsx! { polygon { points } },
        SvgShape::Ellipse { cx, cy, rx, ry } => rsx! { ellipse { cx, cy, rx, ry } },
    }
}

fn render_icon(spec: &'static SvgIconSpec, props: IconProps) -> Element {
    let base = if spec.rtl_flip
        && !props
            .class
            .as_deref()
            .is_some_and(|c| c.split_whitespace().any(|t| t == "cn-rtl-flip"))
    {
        "shrink-0 cn-rtl-flip"
    } else {
        "shrink-0"
    };

    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: cn2(base, props.class.as_deref()),
            ..props.attributes,
            for shape in spec.shapes {
                {render_svg_shape(shape)}
            }
        }
    }
}

/// Lucide `arrow-down` icon.
#[component]
pub fn ArrowDown(props: IconProps) -> Element {
    render_icon(&core_icons::ARROW_DOWN, props)
}

/// Lucide `check` icon.
#[component]
pub fn Check(props: IconProps) -> Element {
    render_icon(&core_icons::CHECK, props)
}

/// Lucide `chevron-down` icon.
#[component]
pub fn ChevronDown(props: IconProps) -> Element {
    render_icon(&core_icons::CHEVRON_DOWN, props)
}

/// Lucide `chevron-left` icon.
#[component]
pub fn ChevronLeft(props: IconProps) -> Element {
    render_icon(&core_icons::CHEVRON_LEFT, props)
}

/// Lucide `chevron-right` icon.
#[component]
pub fn ChevronRight(props: IconProps) -> Element {
    render_icon(&core_icons::CHEVRON_RIGHT, props)
}

/// Lucide `chevron-up` icon.
#[component]
pub fn ChevronUp(props: IconProps) -> Element {
    render_icon(&core_icons::CHEVRON_UP, props)
}

/// Lucide `circle-check` icon.
#[component]
pub fn CircleCheck(props: IconProps) -> Element {
    render_icon(&core_icons::CIRCLE_CHECK, props)
}

/// Lucide `info` icon.
#[component]
pub fn Info(props: IconProps) -> Element {
    render_icon(&core_icons::INFO, props)
}

/// Lucide `loader-2` (`loader-circle`) icon.
#[component]
pub fn Loader2(props: IconProps) -> Element {
    render_icon(&core_icons::LOADER_2, props)
}

/// Lucide `minus` icon.
#[component]
pub fn Minus(props: IconProps) -> Element {
    render_icon(&core_icons::MINUS, props)
}

/// Lucide `more-horizontal` (`ellipsis`) icon.
#[component]
pub fn MoreHorizontal(props: IconProps) -> Element {
    render_icon(&core_icons::MORE_HORIZONTAL, props)
}

/// Lucide `octagon-x` icon.
#[component]
pub fn OctagonX(props: IconProps) -> Element {
    render_icon(&core_icons::OCTAGON_X, props)
}

/// Lucide `panel-left` icon.
#[component]
pub fn PanelLeft(props: IconProps) -> Element {
    render_icon(&core_icons::PANEL_LEFT, props)
}

/// Lucide `search` icon.
#[component]
pub fn Search(props: IconProps) -> Element {
    render_icon(&core_icons::SEARCH, props)
}

/// Lucide `triangle-alert` icon.
#[component]
pub fn TriangleAlert(props: IconProps) -> Element {
    render_icon(&core_icons::TRIANGLE_ALERT, props)
}

/// Lucide `x` icon.
#[component]
pub fn X(props: IconProps) -> Element {
    render_icon(&core_icons::X, props)
}

/// Lucide `circle` icon.
#[component]
pub fn Circle(props: IconProps) -> Element {
    render_icon(&core_icons::CIRCLE, props)
}

/// Lucide `grip-vertical` icon.
#[component]
pub fn GripVertical(props: IconProps) -> Element {
    render_icon(&core_icons::GRIP_VERTICAL, props)
}

/// Lucide `chevrons-up-down` icon.
#[component]
pub fn ChevronsUpDown(props: IconProps) -> Element {
    render_icon(&core_icons::CHEVRONS_UP_DOWN, props)
}

/// Lucide `calendar` icon.
#[component]
pub fn Calendar(props: IconProps) -> Element {
    render_icon(&core_icons::CALENDAR, props)
}

/// Lucide `star` icon.
#[component]
pub fn Star(props: IconProps) -> Element {
    render_icon(&core_icons::STAR, props)
}

/// Lucide `star-half` icon.
#[component]
pub fn StarHalf(props: IconProps) -> Element {
    render_icon(&core_icons::STAR_HALF, props)
}

/// Lucide `arrow-up-right` icon.
#[component]
pub fn ArrowUpRight(props: IconProps) -> Element {
    render_icon(&core_icons::ARROW_UP_RIGHT, props)
}

/// Lucide `bold` icon.
#[component]
pub fn Bold(props: IconProps) -> Element {
    render_icon(&core_icons::BOLD, props)
}

/// Lucide `bookmark` icon.
#[component]
pub fn Bookmark(props: IconProps) -> Element {
    render_icon(&core_icons::BOOKMARK, props)
}

/// Lucide `globe` icon.
#[component]
pub fn Globe(props: IconProps) -> Element {
    render_icon(&core_icons::GLOBE, props)
}

/// Lucide `italic` icon.
#[component]
pub fn Italic(props: IconProps) -> Element {
    render_icon(&core_icons::ITALIC, props)
}

/// Lucide `plus` icon.
#[component]
pub fn Plus(props: IconProps) -> Element {
    render_icon(&core_icons::PLUS, props)
}

/// Lucide `save` icon.
#[component]
pub fn Save(props: IconProps) -> Element {
    render_icon(&core_icons::SAVE, props)
}

/// Lucide `terminal` icon.
#[component]
pub fn Terminal(props: IconProps) -> Element {
    render_icon(&core_icons::TERMINAL, props)
}

/// Lucide `underline` icon.
#[component]
pub fn Underline(props: IconProps) -> Element {
    render_icon(&core_icons::UNDERLINE, props)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_valid_icon_vnode(
        name: &str,
        expected_shapes: usize,
        component: fn(IconProps) -> Element,
    ) {
        let vnode = component(IconProps::default()).expect("icon component must render a VNode");
        let svg = vnode
            .template()
            .static_element(0)
            .unwrap_or_else(|| panic!("{name}: expected root static <svg> element"));
        assert_eq!(svg.tag(), "svg", "{name}: root tag must be svg");
        assert_eq!(
            svg.attribute_value(("xmlns", None)),
            Some("http://www.w3.org/2000/svg"),
            "{name}: missing svg xmlns"
        );
        assert_eq!(
            svg.attribute_value(("viewBox", None)),
            Some("0 0 24 24"),
            "{name}: viewBox must be 0 0 24 24"
        );
        assert_eq!(
            svg.attribute_value(("fill", None)),
            Some("none"),
            "{name}: fill must be none"
        );
        assert_eq!(
            svg.attribute_value(("stroke", None)),
            Some("currentColor"),
            "{name}: stroke must be currentColor"
        );
        assert_eq!(
            svg.attribute_value(("stroke-width", None)),
            Some("2"),
            "{name}: stroke-width must be 2"
        );
        assert_eq!(
            svg.attribute_value(("stroke-linecap", None)),
            Some("round"),
            "{name}: stroke-linecap must be round"
        );
        assert_eq!(
            svg.attribute_value(("stroke-linejoin", None)),
            Some("round"),
            "{name}: stroke-linejoin must be round"
        );
        assert_eq!(
            svg.attribute_value(("aria-hidden", None)),
            Some("true"),
            "{name}: aria-hidden must be true"
        );
        assert_eq!(
            svg.attribute_value(("width", None)),
            None,
            "{name}: must not hardcode width attribute"
        );
        assert_eq!(
            svg.attribute_value(("height", None)),
            None,
            "{name}: must not hardcode height attribute"
        );
        let mut dom = VirtualDom::new_with_props(component, IconProps::default());
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);
        let has_shape_element = mutations.edits.iter().any(|m| {
            matches!(
                m,
                dioxus::core::Mutation::CreateElement { tag, .. }
                    if matches!(
                        tag.as_str(),
                        "path" | "circle" | "rect" | "line" | "polyline" | "polygon" | "ellipse"
                    )
            )
        });
        assert!(
            has_shape_element,
            "{name}: must create at least one SVG shape element"
        );
        // Dioxus clones repeated shape templates (`Clone`), so count per-shape
        // primary geometry attribute mutations (`d`, `r`, `width`, `x1`, `points`).
        let shape_attr_count = mutations
            .edits
            .iter()
            .filter(|m| {
                matches!(
                    m,
                    dioxus::core::Mutation::SetAttribute { name, .. }
                        if matches!(name.as_str(), "d" | "r" | "width" | "x1" | "points")
                )
            })
            .count();
        assert_eq!(
            shape_attr_count, expected_shapes,
            "{name}: rendered SVG shape count must match shadcn_core::icons descriptor"
        );
    }

    #[test]
    fn all_31_icons_render_valid_svg_templates() {
        type IconTestEntry<'a> = (&'a str, &'a SvgIconSpec, fn(IconProps) -> Element);
        let icons: [IconTestEntry<'_>; 31] = [
            ("ArrowDown", &core_icons::ARROW_DOWN, ArrowDown),
            ("ArrowUpRight", &core_icons::ARROW_UP_RIGHT, ArrowUpRight),
            ("Bold", &core_icons::BOLD, Bold),
            ("Bookmark", &core_icons::BOOKMARK, Bookmark),
            ("Calendar", &core_icons::CALENDAR, Calendar),
            ("Check", &core_icons::CHECK, Check),
            ("ChevronDown", &core_icons::CHEVRON_DOWN, ChevronDown),
            ("ChevronLeft", &core_icons::CHEVRON_LEFT, ChevronLeft),
            ("ChevronRight", &core_icons::CHEVRON_RIGHT, ChevronRight),
            ("ChevronUp", &core_icons::CHEVRON_UP, ChevronUp),
            ("CircleCheck", &core_icons::CIRCLE_CHECK, CircleCheck),
            ("Globe", &core_icons::GLOBE, Globe),
            ("Info", &core_icons::INFO, Info),
            ("Italic", &core_icons::ITALIC, Italic),
            ("Loader2", &core_icons::LOADER_2, Loader2),
            ("Minus", &core_icons::MINUS, Minus),
            ("MoreHorizontal", &core_icons::MORE_HORIZONTAL, MoreHorizontal),
            ("OctagonX", &core_icons::OCTAGON_X, OctagonX),
            ("PanelLeft", &core_icons::PANEL_LEFT, PanelLeft),
            ("Plus", &core_icons::PLUS, Plus),
            ("Save", &core_icons::SAVE, Save),
            ("Search", &core_icons::SEARCH, Search),
            ("Star", &core_icons::STAR, Star),
            ("StarHalf", &core_icons::STAR_HALF, StarHalf),
            ("Terminal", &core_icons::TERMINAL, Terminal),
            ("TriangleAlert", &core_icons::TRIANGLE_ALERT, TriangleAlert),
            ("Underline", &core_icons::UNDERLINE, Underline),
            ("X", &core_icons::X, X),
            ("Circle", &core_icons::CIRCLE, Circle),
            ("GripVertical", &core_icons::GRIP_VERTICAL, GripVertical),
            ("ChevronsUpDown", &core_icons::CHEVRONS_UP_DOWN, ChevronsUpDown),
        ];

        for (name, spec, component) in icons {
            assert_valid_icon_vnode(name, spec.shapes.len(), component);
        }
    }

    #[component]
    fn AllIconsScenario() -> Element {
        rsx! {
            div {
                ArrowDown { class: "size-5" }
                ArrowUpRight {}
                Bold {}
                Bookmark {}
                Calendar {}
                Check {}
                ChevronDown {}
                ChevronLeft {}
                ChevronRight {}
                ChevronUp {}
                CircleCheck {}
                Globe {}
                Info {}
                Italic {}
                Loader2 { class: "animate-spin" }
                Minus {}
                MoreHorizontal {}
                OctagonX {}
                PanelLeft {}
                Plus {}
                Save {}
                Search {}
                Star {}
                StarHalf {}
                Terminal {}
                TriangleAlert {}
                Underline {}
                X {}
                Circle {}
                GripVertical {}
                ChevronsUpDown {}
            }
        }
    }

    #[test]
    fn all_31_icons_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(AllIconsScenario);
        dom.rebuild_in_place();
    }

    #[test]
    fn default_icon_class_omits_hardcoded_size_4_and_keeps_shrink_0() {
        let mut dom = VirtualDom::new(|| rsx! { ArrowDown {} });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);
        let class_val = mutations.edits.iter().find_map(|edit| match edit {
            dioxus::core::Mutation::SetAttribute {
                name,
                value: dioxus::core::AttributeValue::Text(val),
                ..
            } if *name == "class" => Some(val.as_str()),
            _ => None,
        });
        assert_eq!(class_val, Some("shrink-0"));
    }
}
