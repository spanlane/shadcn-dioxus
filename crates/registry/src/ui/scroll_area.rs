//! Scroll area components wrapping `monoxus::scroll_area`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::shared::{Direction, Orientation};

pub use monoxus::scroll_area::ScrollAreaType;

/// Component-prefixed orientation alias for [`ScrollBar`].
pub type ScrollAreaOrientation = Orientation;
/// Component-prefixed text direction alias for [`ScrollArea`].
pub type ScrollAreaDirection = Direction;

const SCROLL_AREA_BASE_CLASS: &str = "cn-scroll-area relative";
const SCROLL_AREA_VIEWPORT_BASE_CLASS: &str = "cn-scroll-area-viewport size-full rounded-[inherit] transition-[color,box-shadow] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1";
const SCROLL_AREA_SCROLLBAR_BASE_CLASS: &str =
    "cn-scroll-area-scrollbar flex touch-none p-px transition-colors select-none";
const SCROLL_AREA_THUMB_BASE_CLASS: &str = "cn-scroll-area-thumb relative flex-1 bg-border";

/// Properties for [`ScrollArea`].
#[derive(Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub r#type: ScrollAreaType,
    #[props(default)]
    pub dir: Option<ScrollAreaDirection>,
    #[props(default = 600)]
    pub scroll_hide_delay: u64,
    #[props(default = ScrollAreaOrientation::Vertical)]
    pub orientation: ScrollAreaOrientation,
    #[props(default, into)]
    pub scrollbar_x_class: Option<String>,
    #[props(default, into)]
    pub scrollbar_y_class: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

const fn scroll_area_axes(orientation: ScrollAreaOrientation) -> (bool, bool) {
    match orientation {
        ScrollAreaOrientation::Vertical => (true, false),
        ScrollAreaOrientation::Horizontal => (false, true),
        ScrollAreaOrientation::Both => (true, true),
    }
}

/// Custom-styled scrollable container wrapping `monoxus::scroll_area::ScrollAreaRoot`,
/// `ScrollAreaViewport`, conditional vertical/horizontal [`ScrollBar`]s (vertical by default),
/// and `ScrollAreaCorner`.
#[component]
pub fn ScrollArea(props: ScrollAreaProps) -> Element {
    let merged_class = crate::utils::cn2(SCROLL_AREA_BASE_CLASS, props.class.as_deref());
    let viewport_class = crate::utils::cn2(SCROLL_AREA_VIEWPORT_BASE_CLASS, None);
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "scroll-area", None, false)],
        props.attributes,
    );
    let (show_vertical, show_horizontal) = scroll_area_axes(props.orientation);

    rsx! {
        monoxus::scroll_area::ScrollAreaRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            r#type: props.r#type,
            dir: props.dir,
            scroll_hide_delay: props.scroll_hide_delay,
            child: props.child,
            attributes: attributes,
            monoxus::scroll_area::ScrollAreaViewport {
                class: viewport_class,
                attributes: vec![Attribute::new(
                    "data-slot",
                    "scroll-area-viewport",
                    None,
                    false,
                )],
                {props.children}
            }
            if show_vertical {
                ScrollBar {
                    orientation: ScrollAreaOrientation::Vertical,
                    class: props.scrollbar_y_class,
                }
            }
            if show_horizontal {
                ScrollBar {
                    orientation: ScrollAreaOrientation::Horizontal,
                    class: props.scrollbar_x_class,
                }
            }
            monoxus::scroll_area::ScrollAreaCorner {}
        }
    }
}

/// Properties for [`ScrollBar`].
#[derive(Clone, PartialEq, Props)]
pub struct ScrollBarProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ScrollAreaOrientation::Vertical)]
    pub orientation: ScrollAreaOrientation,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Custom scrollbar track and thumb wrapping `monoxus::scroll_area::ScrollAreaScrollbar`
/// and `ScrollAreaThumb`, defaulting to `ScrollAreaOrientation::Vertical`.
#[component]
pub fn ScrollBar(props: ScrollBarProps) -> Element {
    let merged_class = crate::utils::cn2(SCROLL_AREA_SCROLLBAR_BASE_CLASS, props.class.as_deref());
    let thumb_class = crate::utils::cn2(SCROLL_AREA_THUMB_BASE_CLASS, None);
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "scroll-area-scrollbar",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::scroll_area::ScrollAreaScrollbar {
            id: props.id,
            orientation: props.orientation,
            force_mount: props.force_mount,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            monoxus::scroll_area::ScrollAreaThumb {
                class: thumb_class,
                attributes: vec![Attribute::new(
                    "data-slot",
                    "scroll-area-thumb",
                    None,
                    false,
                )],
            }
        }
    }
}

pub use self::{
    ScrollArea as Root,
    ScrollAreaProps as RootProps,
    ScrollBar as Scrollbar,
    ScrollBarProps as ScrollbarProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_area_base_tokens_and_defaults_are_consistent() {
        let viewport_tokens: Vec<&str> =
            SCROLL_AREA_VIEWPORT_BASE_CLASS.split_whitespace().collect();
        assert!(viewport_tokens.contains(&"size-full"));
        assert!(viewport_tokens.contains(&"outline-none"));

        let bar_tokens: Vec<&str> = SCROLL_AREA_SCROLLBAR_BASE_CLASS
            .split_whitespace()
            .collect();
        assert!(bar_tokens.contains(&"flex"));
        assert!(bar_tokens.contains(&"touch-none"));
        assert!(bar_tokens.contains(&"select-none"));

        let thumb_tokens: Vec<&str> = SCROLL_AREA_THUMB_BASE_CLASS.split_whitespace().collect();
        assert!(thumb_tokens.contains(&"relative"));
        assert!(thumb_tokens.contains(&"flex-1"));
        assert!(thumb_tokens.contains(&"bg-border"));
    }

    #[test]
    fn scroll_area_and_scrollbar_mount_with_vertical_default() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured_root: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_bar: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));

        type AttrLog = Rc<RefCell<Vec<(String, String)>>>;
        let mut dom = VirtualDom::new_with_props(
            |(root_cap, bar_cap): (AttrLog, AttrLog)| {
                rsx! {
                    ScrollArea {
                        r#type: ScrollAreaType::Always,
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = root_cap.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! { div { ..attrs } }
                        }),
                        p { "Scrollable content" }
                    }
                    monoxus::scroll_area::ScrollAreaRoot {
                        r#type: ScrollAreaType::Always,
                        ScrollBar {
                            force_mount: true,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let mut out = bar_cap.borrow_mut();
                                for attr in &attrs {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! { div { ..attrs } }
                            }),
                        }
                    }
                }
            },
            (captured_root.clone(), captured_bar.clone()),
        );
        dom.rebuild_in_place();

        let root_attrs = captured_root.borrow();
        assert!(
            root_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "scroll-area"),
            "expected data-slot=scroll-area, got: {root_attrs:?}"
        );

        let bar_attrs = captured_bar.borrow();
        assert!(
            bar_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "scroll-area-scrollbar"),
            "expected data-slot=scroll-area-scrollbar, got: {bar_attrs:?}"
        );
        assert!(
            bar_attrs
                .iter()
                .any(|(k, v)| k == "data-orientation" && v == "vertical"),
            "expected default data-orientation=vertical, got: {bar_attrs:?}"
        );
    }

    #[test]
    fn scroll_area_axes_mapping() {
        assert_eq!(
            scroll_area_axes(ScrollAreaOrientation::Vertical),
            (true, false)
        );
        assert_eq!(
            scroll_area_axes(ScrollAreaOrientation::Horizontal),
            (false, true)
        );
        assert_eq!(scroll_area_axes(ScrollAreaOrientation::Both), (true, true));
    }

    #[test]
    fn scroll_area_orientation_sets_expected_monoxus_scrollbar_flags() {
        use std::cell::RefCell;
        use std::rc::Rc;

        #[component]
        fn ScrollAreaContextProbe(flags: Rc<RefCell<(bool, bool)>>) -> Element {
            let ctx = use_context::<monoxus::scroll_area::ScrollAreaContext>();
            *flags.borrow_mut() = (
                ctx.runtime.scrollbar_x_enabled(),
                ctx.runtime.scrollbar_y_enabled(),
            );
            rsx! { div { "probe" } }
        }

        fn collect_class_attrs(mutations: &dioxus::core::Mutations) -> Vec<String> {
            mutations
                .edits
                .iter()
                .filter_map(|edit| match edit {
                    dioxus::core::Mutation::SetAttribute {
                        name,
                        value: dioxus::core::AttributeValue::Text(val),
                        ..
                    } if name == "class" => Some(val.clone()),
                    _ => None,
                })
                .collect()
        }

        // Default orientation (omitted -> Vertical): x=false, y=true, only scrollbar_y_class forwarded.
        {
            let flags = Rc::new(RefCell::new((false, false)));
            let mut dom = VirtualDom::new_with_props(
                |flags: Rc<RefCell<(bool, bool)>>| {
                    rsx! {
                        ScrollArea {
                            r#type: ScrollAreaType::Always,
                            scrollbar_x_class: "custom-x-bar",
                            scrollbar_y_class: "custom-y-bar",
                            ScrollAreaContextProbe { flags }
                        }
                    }
                },
                flags.clone(),
            );
            let mut mutations = dioxus::core::Mutations::default();
            dom.rebuild(&mut mutations);
            dom.render_immediate(&mut mutations);
            dom.render_immediate(&mut mutations);

            assert_eq!(
                *flags.borrow(),
                (false, true),
                "default ScrollArea should enable only vertical scrollbar"
            );
            let classes = collect_class_attrs(&mutations);
            assert!(
                classes
                    .iter()
                    .any(|c| c.contains("cn-scroll-area-scrollbar") && c.contains("custom-y-bar")),
                "expected vertical scrollbar to receive scrollbar_y_class, got: {classes:?}"
            );
            assert!(
                !classes.iter().any(|c| c.contains("custom-x-bar")),
                "did not expect horizontal scrollbar class when orientation is Vertical, got: {classes:?}"
            );
        }

        // Horizontal orientation: x=true, y=false, only scrollbar_x_class forwarded.
        {
            let flags = Rc::new(RefCell::new((false, false)));
            let mut dom = VirtualDom::new_with_props(
                |flags: Rc<RefCell<(bool, bool)>>| {
                    rsx! {
                        ScrollArea {
                            r#type: ScrollAreaType::Always,
                            orientation: ScrollAreaOrientation::Horizontal,
                            scrollbar_x_class: "custom-x-bar",
                            scrollbar_y_class: "custom-y-bar",
                            ScrollAreaContextProbe { flags }
                        }
                    }
                },
                flags.clone(),
            );
            let mut mutations = dioxus::core::Mutations::default();
            dom.rebuild(&mut mutations);
            dom.render_immediate(&mut mutations);
            dom.render_immediate(&mut mutations);

            assert_eq!(
                *flags.borrow(),
                (true, false),
                "Horizontal ScrollArea should enable only horizontal scrollbar"
            );
            let classes = collect_class_attrs(&mutations);
            assert!(
                classes
                    .iter()
                    .any(|c| c.contains("cn-scroll-area-scrollbar") && c.contains("custom-x-bar")),
                "expected horizontal scrollbar to receive scrollbar_x_class, got: {classes:?}"
            );
            assert!(
                !classes.iter().any(|c| c.contains("custom-y-bar")),
                "did not expect vertical scrollbar class when orientation is Horizontal, got: {classes:?}"
            );
        }

        // Both orientation: x=true, y=true, both scrollbar_x_class and scrollbar_y_class forwarded.
        {
            let flags = Rc::new(RefCell::new((false, false)));
            let mut dom = VirtualDom::new_with_props(
                |flags: Rc<RefCell<(bool, bool)>>| {
                    rsx! {
                        ScrollArea {
                            r#type: ScrollAreaType::Always,
                            orientation: ScrollAreaOrientation::Both,
                            scrollbar_x_class: "custom-x-bar",
                            scrollbar_y_class: "custom-y-bar",
                            ScrollAreaContextProbe { flags }
                        }
                    }
                },
                flags.clone(),
            );
            let mut mutations = dioxus::core::Mutations::default();
            dom.rebuild(&mut mutations);
            dom.render_immediate(&mut mutations);
            dom.render_immediate(&mut mutations);

            assert_eq!(
                *flags.borrow(),
                (true, true),
                "Both ScrollArea should enable both horizontal and vertical scrollbars"
            );
            let classes = collect_class_attrs(&mutations);
            assert!(
                classes
                    .iter()
                    .any(|c| c.contains("cn-scroll-area-scrollbar") && c.contains("custom-x-bar")),
                "expected horizontal scrollbar to receive scrollbar_x_class, got: {classes:?}"
            );
            assert!(
                classes
                    .iter()
                    .any(|c| c.contains("cn-scroll-area-scrollbar") && c.contains("custom-y-bar")),
                "expected vertical scrollbar to receive scrollbar_y_class, got: {classes:?}"
            );
        }
    }

    #[test]
    fn scrollbar_horizontal_emits_horizontal_data_orientation() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured_bar: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));

        let mut dom = VirtualDom::new_with_props(
            |bar_cap: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    monoxus::scroll_area::ScrollAreaRoot {
                        r#type: ScrollAreaType::Always,
                        ScrollBar {
                            orientation: ScrollAreaOrientation::Horizontal,
                            force_mount: true,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let mut out = bar_cap.borrow_mut();
                                for attr in &attrs {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! { div { ..attrs } }
                            }),
                        }
                    }
                }
            },
            captured_bar.clone(),
        );
        dom.rebuild_in_place();

        let bar_attrs = captured_bar.borrow();
        assert!(
            bar_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "scroll-area-scrollbar"),
            "expected data-slot=scroll-area-scrollbar, got: {bar_attrs:?}"
        );
        assert!(
            bar_attrs
                .iter()
                .any(|(k, v)| k == "data-orientation" && v == "horizontal"),
            "expected data-orientation=horizontal, got: {bar_attrs:?}"
        );
    }
}
