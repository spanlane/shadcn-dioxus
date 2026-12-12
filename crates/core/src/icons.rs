//! Pure `#![no_std]` Lucide v1.14.0 SVG icon vector descriptors.
//!
//! # Attribution & License
//!
//! SVG path and shape geometries in this module are sourced from Lucide v1.14.0
//! (commit `56e49f12166312f04af4cfd862621c93cf583979`), licensed under the ISC
//! License (MIT-compatible).

#[cfg(feature = "serde")]
use serde::Serialize;

/// A single SVG geometry primitive inside an [`SvgIconSpec`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub enum SvgShape {
    Path {
        d: &'static str,
    },
    Circle {
        cx: &'static str,
        cy: &'static str,
        r: &'static str,
    },
    Rect {
        width: &'static str,
        height: &'static str,
        x: &'static str,
        y: &'static str,
        rx: Option<&'static str>,
        ry: Option<&'static str>,
    },
    Line {
        x1: &'static str,
        x2: &'static str,
        y1: &'static str,
        y2: &'static str,
    },
    Polyline {
        points: &'static str,
    },
    Polygon {
        points: &'static str,
    },
    Ellipse {
        cx: &'static str,
        cy: &'static str,
        rx: &'static str,
        ry: &'static str,
    },
}

/// Pure vector descriptor for a Lucide icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct SvgIconSpec {
    pub name: &'static str,
    pub view_box: &'static str,
    pub stroke_width: &'static str,
    pub rtl_flip: bool,
    pub shapes: &'static [SvgShape],
}

/// Lucide `arrow-down` vector descriptor.
pub const ARROW_DOWN: SvgIconSpec = SvgIconSpec {
    name: "arrow-down",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M12 5v14" },
        SvgShape::Path { d: "m19 12-7 7-7-7" },
    ],
};

/// Lucide `check` vector descriptor.
pub const CHECK: SvgIconSpec = SvgIconSpec {
    name: "check",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M20 6 9 17l-5-5" },
    ],
};

/// Lucide `chevron-down` vector descriptor.
pub const CHEVRON_DOWN: SvgIconSpec = SvgIconSpec {
    name: "chevron-down",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "m6 9 6 6 6-6" },
    ],
};

/// Lucide `chevron-left` vector descriptor.
pub const CHEVRON_LEFT: SvgIconSpec = SvgIconSpec {
    name: "chevron-left",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "m15 18-6-6 6-6" },
    ],
};

/// Lucide `chevron-right` vector descriptor.
pub const CHEVRON_RIGHT: SvgIconSpec = SvgIconSpec {
    name: "chevron-right",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "m9 18 6-6-6-6" },
    ],
};

/// Lucide `chevron-up` vector descriptor.
pub const CHEVRON_UP: SvgIconSpec = SvgIconSpec {
    name: "chevron-up",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "m18 15-6-6-6 6" },
    ],
};

/// Lucide `circle-check` vector descriptor.
pub const CIRCLE_CHECK: SvgIconSpec = SvgIconSpec {
    name: "circle-check",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Circle { cx: "12", cy: "12", r: "10" },
        SvgShape::Path { d: "m9 12 2 2 4-4" },
    ],
};

/// Lucide `info` vector descriptor.
pub const INFO: SvgIconSpec = SvgIconSpec {
    name: "info",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Circle { cx: "12", cy: "12", r: "10" },
        SvgShape::Path { d: "M12 16v-4" },
        SvgShape::Path { d: "M12 8h.01" },
    ],
};

/// Lucide `loader-2` vector descriptor.
pub const LOADER_2: SvgIconSpec = SvgIconSpec {
    name: "loader-2",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M21 12a9 9 0 1 1-6.219-8.56" },
    ],
};

/// Lucide `minus` vector descriptor.
pub const MINUS: SvgIconSpec = SvgIconSpec {
    name: "minus",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M5 12h14" },
    ],
};

/// Lucide `more-horizontal` vector descriptor.
pub const MORE_HORIZONTAL: SvgIconSpec = SvgIconSpec {
    name: "more-horizontal",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Circle { cx: "12", cy: "12", r: "1" },
        SvgShape::Circle { cx: "19", cy: "12", r: "1" },
        SvgShape::Circle { cx: "5", cy: "12", r: "1" },
    ],
};

/// Lucide `octagon-x` vector descriptor.
pub const OCTAGON_X: SvgIconSpec = SvgIconSpec {
    name: "octagon-x",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "m15 9-6 6" },
        SvgShape::Path { d: "M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z" },
        SvgShape::Path { d: "m9 9 6 6" },
    ],
};

/// Lucide `panel-left` vector descriptor.
pub const PANEL_LEFT: SvgIconSpec = SvgIconSpec {
    name: "panel-left",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Rect { width: "18", height: "18", x: "3", y: "3", rx: Some("2"), ry: None },
        SvgShape::Path { d: "M9 3v18" },
    ],
};

/// Lucide `search` vector descriptor.
pub const SEARCH: SvgIconSpec = SvgIconSpec {
    name: "search",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "m21 21-4.34-4.34" },
        SvgShape::Circle { cx: "11", cy: "11", r: "8" },
    ],
};

/// Lucide `triangle-alert` vector descriptor.
pub const TRIANGLE_ALERT: SvgIconSpec = SvgIconSpec {
    name: "triangle-alert",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" },
        SvgShape::Path { d: "M12 9v4" },
        SvgShape::Path { d: "M12 17h.01" },
    ],
};

/// Lucide `x` vector descriptor.
pub const X: SvgIconSpec = SvgIconSpec {
    name: "x",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M18 6 6 18" },
        SvgShape::Path { d: "m6 6 12 12" },
    ],
};

/// Lucide `circle` vector descriptor.
pub const CIRCLE: SvgIconSpec = SvgIconSpec {
    name: "circle",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Circle { cx: "12", cy: "12", r: "10" },
    ],
};

/// Lucide `grip-vertical` vector descriptor.
pub const GRIP_VERTICAL: SvgIconSpec = SvgIconSpec {
    name: "grip-vertical",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Circle { cx: "9", cy: "12", r: "1" },
        SvgShape::Circle { cx: "9", cy: "5", r: "1" },
        SvgShape::Circle { cx: "9", cy: "19", r: "1" },
        SvgShape::Circle { cx: "15", cy: "12", r: "1" },
        SvgShape::Circle { cx: "15", cy: "5", r: "1" },
        SvgShape::Circle { cx: "15", cy: "19", r: "1" },
    ],
};

/// Lucide `chevrons-up-down` vector descriptor.
pub const CHEVRONS_UP_DOWN: SvgIconSpec = SvgIconSpec {
    name: "chevrons-up-down",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "m7 15 5 5 5-5" },
        SvgShape::Path { d: "m7 9 5-5 5 5" },
    ],
};

/// Lucide `calendar` vector descriptor.
pub const CALENDAR: SvgIconSpec = SvgIconSpec {
    name: "calendar",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M8 2v4" },
        SvgShape::Path { d: "M16 2v4" },
        SvgShape::Rect { width: "18", height: "18", x: "3", y: "4", rx: Some("2"), ry: None },
        SvgShape::Path { d: "M3 10h18" },
    ],
};

/// Lucide `star` vector descriptor.
pub const STAR: SvgIconSpec = SvgIconSpec {
    name: "star",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z" },
    ],
};

/// Lucide `star-half` vector descriptor.
pub const STAR_HALF: SvgIconSpec = SvgIconSpec {
    name: "star-half",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: true,
    shapes: &[
        SvgShape::Path { d: "M12 18.338a2.1 2.1 0 0 0-.987.244L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16l2.309-4.679A.53.53 0 0 1 12 2" },
    ],
};

/// Lucide `arrow-up-right` vector descriptor.
pub const ARROW_UP_RIGHT: SvgIconSpec = SvgIconSpec {
    name: "arrow-up-right",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M7 7h10v10" },
        SvgShape::Path { d: "M7 17 17 7" },
    ],
};

/// Lucide `bold` vector descriptor.
pub const BOLD: SvgIconSpec = SvgIconSpec {
    name: "bold",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8" },
    ],
};

/// Lucide `bookmark` vector descriptor.
pub const BOOKMARK: SvgIconSpec = SvgIconSpec {
    name: "bookmark",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z" },
    ],
};

/// Lucide `globe` vector descriptor.
pub const GLOBE: SvgIconSpec = SvgIconSpec {
    name: "globe",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Circle { cx: "12", cy: "12", r: "10" },
        SvgShape::Path { d: "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" },
        SvgShape::Path { d: "M2 12h20" },
    ],
};

/// Lucide `italic` vector descriptor.
pub const ITALIC: SvgIconSpec = SvgIconSpec {
    name: "italic",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Line { x1: "19", x2: "10", y1: "4", y2: "4" },
        SvgShape::Line { x1: "14", x2: "5", y1: "20", y2: "20" },
        SvgShape::Line { x1: "15", x2: "9", y1: "4", y2: "20" },
    ],
};

/// Lucide `plus` vector descriptor.
pub const PLUS: SvgIconSpec = SvgIconSpec {
    name: "plus",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M5 12h14" },
        SvgShape::Path { d: "M12 5v14" },
    ],
};

/// Lucide `save` vector descriptor.
pub const SAVE: SvgIconSpec = SvgIconSpec {
    name: "save",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z" },
        SvgShape::Path { d: "M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7" },
        SvgShape::Path { d: "M7 3v4a1 1 0 0 0 1 1h7" },
    ],
};

/// Lucide `terminal` vector descriptor.
pub const TERMINAL: SvgIconSpec = SvgIconSpec {
    name: "terminal",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M12 19h8" },
        SvgShape::Path { d: "m4 17 6-6-6-6" },
    ],
};

/// Lucide `underline` vector descriptor.
pub const UNDERLINE: SvgIconSpec = SvgIconSpec {
    name: "underline",
    view_box: "0 0 24 24",
    stroke_width: "2",
    rtl_flip: false,
    shapes: &[
        SvgShape::Path { d: "M6 4v6a6 6 0 0 0 12 0V4" },
        SvgShape::Line { x1: "4", x2: "20", y1: "20", y2: "20" },
    ],
};

/// All 31 canonical Lucide v1.14.0 icon descriptors.
pub const ALL_ICONS: &[&SvgIconSpec] = &[
    &ARROW_DOWN,
    &CHECK,
    &CHEVRON_DOWN,
    &CHEVRON_LEFT,
    &CHEVRON_RIGHT,
    &CHEVRON_UP,
    &CIRCLE_CHECK,
    &INFO,
    &LOADER_2,
    &MINUS,
    &MORE_HORIZONTAL,
    &OCTAGON_X,
    &PANEL_LEFT,
    &SEARCH,
    &TRIANGLE_ALERT,
    &X,
    &CIRCLE,
    &GRIP_VERTICAL,
    &CHEVRONS_UP_DOWN,
    &CALENDAR,
    &STAR,
    &STAR_HALF,
    &ARROW_UP_RIGHT,
    &BOLD,
    &BOOKMARK,
    &GLOBE,
    &ITALIC,
    &PLUS,
    &SAVE,
    &TERMINAL,
    &UNDERLINE,
];

/// Looks up a Lucide icon descriptor by kebab-case name (e.g. `"chevron-down"`).
pub fn find_icon(name: &str) -> Option<&'static SvgIconSpec> {
    ALL_ICONS.iter().copied().find(|spec| spec.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_31_icon_specs_are_valid_and_lookup_succeeds() {
        assert_eq!(ALL_ICONS.len(), 31);
        for spec in ALL_ICONS {
            assert!(!spec.name.is_empty());
            assert_eq!(spec.view_box, "0 0 24 24");
            assert_eq!(spec.stroke_width, "2");
            assert!(!spec.shapes.is_empty(), "icon {} has no shapes", spec.name);
            assert_eq!(find_icon(spec.name), Some(*spec));
        }
        const {
            assert!(STAR_HALF.rtl_flip);
            assert!(!ARROW_DOWN.rtl_flip);
        }
        assert!(find_icon("does-not-exist").is_none());
    }
}
