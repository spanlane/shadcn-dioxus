//! Authentic Lucide v1.14.0 SVG icons rendered as pure Dioxus RSX components.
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

/// Lucide `arrow-down` icon.
#[component]
pub fn ArrowDown(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M12 5v14" }
            path { d: "m19 12-7 7-7-7" }
        }
    }
}

/// Lucide `check` icon.
#[component]
pub fn Check(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M20 6 9 17l-5-5" }
        }
    }
}

/// Lucide `chevron-down` icon.
#[component]
pub fn ChevronDown(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "m6 9 6 6 6-6" }
        }
    }
}

/// Lucide `chevron-left` icon.
#[component]
pub fn ChevronLeft(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "m15 18-6-6 6-6" }
        }
    }
}

/// Lucide `chevron-right` icon.
#[component]
pub fn ChevronRight(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "m9 18 6-6-6-6" }
        }
    }
}

/// Lucide `chevron-up` icon.
#[component]
pub fn ChevronUp(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "m18 15-6-6-6 6" }
        }
    }
}

/// Lucide `circle-check` icon.
#[component]
pub fn CircleCheck(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            circle { cx: "12", cy: "12", r: "10" }
            path { d: "m9 12 2 2 4-4" }
        }
    }
}

/// Lucide `info` icon.
#[component]
pub fn Info(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            circle { cx: "12", cy: "12", r: "10" }
            path { d: "M12 16v-4" }
            path { d: "M12 8h.01" }
        }
    }
}

/// Lucide `loader-2` (`loader-circle`) icon.
#[component]
pub fn Loader2(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M21 12a9 9 0 1 1-6.219-8.56" }
        }
    }
}

/// Lucide `minus` icon.
#[component]
pub fn Minus(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M5 12h14" }
        }
    }
}

/// Lucide `more-horizontal` (`ellipsis`) icon.
#[component]
pub fn MoreHorizontal(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            circle { cx: "12", cy: "12", r: "1" }
            circle { cx: "19", cy: "12", r: "1" }
            circle { cx: "5", cy: "12", r: "1" }
        }
    }
}

/// Lucide `octagon-x` icon.
#[component]
pub fn OctagonX(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "m15 9-6 6" }
            path { d: "M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z" }
            path { d: "m9 9 6 6" }
        }
    }
}

/// Lucide `panel-left` icon.
#[component]
pub fn PanelLeft(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
            path { d: "M9 3v18" }
        }
    }
}

/// Lucide `search` icon.
#[component]
pub fn Search(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "m21 21-4.34-4.34" }
            circle { cx: "11", cy: "11", r: "8" }
        }
    }
}

/// Lucide `triangle-alert` icon.
#[component]
pub fn TriangleAlert(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" }
            path { d: "M12 9v4" }
            path { d: "M12 17h.01" }
        }
    }
}

/// Lucide `x` icon.
#[component]
pub fn X(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M18 6 6 18" }
            path { d: "m6 6 12 12" }
        }
    }
}

/// Lucide `circle` icon.
#[component]
pub fn Circle(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            circle { cx: "12", cy: "12", r: "10" }
        }
    }
}

/// Lucide `grip-vertical` icon.
#[component]
pub fn GripVertical(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            circle { cx: "9", cy: "12", r: "1" }
            circle { cx: "9", cy: "5", r: "1" }
            circle { cx: "9", cy: "19", r: "1" }
            circle { cx: "15", cy: "12", r: "1" }
            circle { cx: "15", cy: "5", r: "1" }
            circle { cx: "15", cy: "19", r: "1" }
        }
    }
}

/// Lucide `chevrons-up-down` icon.
#[component]
pub fn ChevronsUpDown(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "m7 15 5 5 5-5" }
            path { d: "m7 9 5-5 5 5" }
        }
    }
}

/// Lucide `calendar` icon.
#[component]
pub fn Calendar(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M8 2v4" }
            path { d: "M16 2v4" }
            rect { width: "18", height: "18", x: "3", y: "4", rx: "2" }
            path { d: "M3 10h18" }
        }
    }
}

/// Lucide `star` icon.
#[component]
pub fn Star(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z" }
        }
    }
}

/// Lucide `star-half` icon.
#[component]
pub fn StarHalf(props: IconProps) -> Element {
    let base = if props
        .class
        .as_deref()
        .is_some_and(|c| c.split_whitespace().any(|t| t == "cn-rtl-flip"))
    {
        "shrink-0"
    } else {
        "shrink-0 cn-rtl-flip"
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
            path { d: "M12 18.338a2.1 2.1 0 0 0-.987.244L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16l2.309-4.679A.53.53 0 0 1 12 2" }
        }
    }
}

/// Lucide `arrow-up-right` icon.
#[component]
pub fn ArrowUpRight(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M7 7h10v10" }
            path { d: "M7 17 17 7" }
        }
    }
}

/// Lucide `bold` icon.
#[component]
pub fn Bold(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8" }
        }
    }
}

/// Lucide `bookmark` icon.
#[component]
pub fn Bookmark(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z" }
        }
    }
}

/// Lucide `globe` icon.
#[component]
pub fn Globe(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            circle { cx: "12", cy: "12", r: "10" }
            path { d: "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" }
            path { d: "M2 12h20" }
        }
    }
}

/// Lucide `italic` icon.
#[component]
pub fn Italic(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            line { x1: "19", x2: "10", y1: "4", y2: "4" }
            line { x1: "14", x2: "5", y1: "20", y2: "20" }
            line { x1: "15", x2: "9", y1: "4", y2: "20" }
        }
    }
}

/// Lucide `plus` icon.
#[component]
pub fn Plus(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M5 12h14" }
            path { d: "M12 5v14" }
        }
    }
}

/// Lucide `save` icon.
#[component]
pub fn Save(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z" }
            path { d: "M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7" }
            path { d: "M7 3v4a1 1 0 0 0 1 1h7" }
        }
    }
}

/// Lucide `terminal` icon.
#[component]
pub fn Terminal(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M12 19h8" }
            path { d: "m4 17 6-6-6-6" }
        }
    }
}

/// Lucide `underline` icon.
#[component]
pub fn Underline(props: IconProps) -> Element {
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
            class: cn2("shrink-0", props.class.as_deref()),
            ..props.attributes,
            path { d: "M6 4v6a6 6 0 0 0 12 0V4" }
            line { x1: "4", x2: "20", y1: "20", y2: "20" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_valid_icon_vnode(name: &str, element: Element) {
        let vnode = element.expect("icon component must render a VNode");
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
        assert!(
            svg.children().count() > 0,
            "{name}: must contain at least one SVG shape child"
        );
    }

    #[test]
    fn all_31_icons_render_valid_svg_templates() {
        let icons: [(&str, fn(IconProps) -> Element); 31] = [
            ("ArrowDown", ArrowDown),
            ("ArrowUpRight", ArrowUpRight),
            ("Bold", Bold),
            ("Bookmark", Bookmark),
            ("Calendar", Calendar),
            ("Check", Check),
            ("ChevronDown", ChevronDown),
            ("ChevronLeft", ChevronLeft),
            ("ChevronRight", ChevronRight),
            ("ChevronUp", ChevronUp),
            ("CircleCheck", CircleCheck),
            ("Globe", Globe),
            ("Info", Info),
            ("Italic", Italic),
            ("Loader2", Loader2),
            ("Minus", Minus),
            ("MoreHorizontal", MoreHorizontal),
            ("OctagonX", OctagonX),
            ("PanelLeft", PanelLeft),
            ("Plus", Plus),
            ("Save", Save),
            ("Search", Search),
            ("Star", Star),
            ("StarHalf", StarHalf),
            ("Terminal", Terminal),
            ("TriangleAlert", TriangleAlert),
            ("Underline", Underline),
            ("X", X),
            ("Circle", Circle),
            ("GripVertical", GripVertical),
            ("ChevronsUpDown", ChevronsUpDown),
        ];

        for (name, component) in icons {
            assert_valid_icon_vnode(name, component(IconProps::default()));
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
