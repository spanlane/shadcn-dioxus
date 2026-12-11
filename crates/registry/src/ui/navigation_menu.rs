//! Navigation menu components wrapping `monoxus::navigation_menu`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::shared::{Direction, Orientation};
use monoxus::kernel::ChangeEvent;
use monoxus::navigation_menu::{
    EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent, NAVIGATION_MENU_DEFAULT_DELAY_MS,
    NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS, NavigationMenuLinkSelectEvent, PointerDownOutsideEvent,
};

pub use monoxus::navigation_menu::{NavigationMenuActivationMode, NavigationMenuOutsideBehavior};

/// Component-prefixed orientation alias for [`NavigationMenu`].
pub type NavigationMenuOrientation = Orientation;

const NAVIGATION_MENU_BASE_CLASS: &str = "cn-navigation-menu group/navigation-menu relative flex max-w-max flex-1 items-center justify-center";
const NAVIGATION_MENU_LIST_BASE_CLASS: &str =
    "cn-navigation-menu-list group flex flex-1 list-none items-center justify-center";
const NAVIGATION_MENU_ITEM_BASE_CLASS: &str = "cn-navigation-menu-item relative";
const NAVIGATION_MENU_TRIGGER_BASE_CLASS: &str = "cn-navigation-menu-trigger group/navigation-menu-trigger inline-flex h-9 w-max items-center justify-center outline-none disabled:pointer-events-none";
const NAVIGATION_MENU_TRIGGER_ICON_CLASS: &str = "cn-navigation-menu-trigger-icon";
const NAVIGATION_MENU_CONTENT_BASE_CLASS: &str = "cn-navigation-menu-content top-0 start-0 w-full group-data-[viewport=false]/navigation-menu:top-full group-data-[viewport=false]/navigation-menu:z-50 group-data-[viewport=false]/navigation-menu:mt-1.5 group-data-[viewport=false]/navigation-menu:overflow-hidden **:data-[slot=navigation-menu-link]:focus:ring-0 **:data-[slot=navigation-menu-link]:focus:outline-none md:absolute md:w-auto";
const NAVIGATION_MENU_VIEWPORT_WRAPPER_CLASS: &str =
    "cn-navigation-menu-viewport-wrapper absolute top-full start-0 isolate z-50 flex justify-center";
const NAVIGATION_MENU_VIEWPORT_BASE_CLASS: &str = "cn-navigation-menu-viewport origin-top relative mt-1.5 h-(--radix-navigation-menu-viewport-height) w-full overflow-hidden transition-[width,height,transform,opacity] duration-200 ease-[cubic-bezier(0.22,1,0.36,1)] data-instant:transition-none data-starting-style:transform-[scale(0.9)] data-starting-style:opacity-0 data-ending-style:transform-[scale(0.9)] data-ending-style:opacity-0 md:w-(--radix-navigation-menu-viewport-width)";
const NAVIGATION_MENU_LINK_BASE_CLASS: &str = "cn-navigation-menu-link";
const NAVIGATION_MENU_INDICATOR_BASE_CLASS: &str =
    "cn-navigation-menu-indicator top-full z-1 flex h-1.5 items-end justify-center overflow-hidden";
const NAVIGATION_MENU_INDICATOR_ARROW_CLASS: &str =
    "cn-navigation-menu-indicator-arrow relative top-[60%] h-2 w-2 rotate-45";

/// Returns the canonical Tailwind class string for a [`NavigationMenuTrigger`]
/// or top-level trigger-styled [`NavigationMenuLink`].
#[must_use]
pub fn navigation_menu_trigger_style() -> String {
    crate::utils::cn2(NAVIGATION_MENU_TRIGGER_BASE_CLASS, None)
}

/// Properties for [`NavigationMenu`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = true)]
    pub viewport: bool,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default = NAVIGATION_MENU_DEFAULT_DELAY_MS)]
    pub delay_duration: u64,
    #[props(default = NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS)]
    pub skip_delay_duration: u64,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default = NavigationMenuOrientation::Horizontal)]
    pub orientation: NavigationMenuOrientation,
    #[props(default)]
    pub activation_mode: NavigationMenuActivationMode,
    #[props(default = Some("Main".to_string()), into)]
    pub aria_label: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Root navigation menu landmark wrapping `monoxus::navigation_menu::NavigationMenuRoot`.
///
/// Renders [`NavigationMenuViewport`] automatically when `viewport` is `true` (default).
#[component]
pub fn NavigationMenu(props: NavigationMenuProps) -> Element {
    let merged_class = crate::utils::cn2(NAVIGATION_MENU_BASE_CLASS, props.class.as_deref());
    let viewport_attr = if props.viewport { "true" } else { "false" };
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "navigation-menu", None, false),
            Attribute::new("data-viewport", viewport_attr, None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::navigation_menu::NavigationMenuRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            on_value_change_details: props.on_value_change_details,
            delay_duration: props.delay_duration,
            skip_delay_duration: props.skip_delay_duration,
            dir: props.dir,
            orientation: props.orientation,
            activation_mode: props.activation_mode,
            aria_label: props.aria_label,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
            if props.viewport {
                NavigationMenuViewport {}
            }
        }
    }
}

/// Properties for [`NavigationMenuList`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuListProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Top-level item list inside [`NavigationMenu`] wrapping `monoxus::navigation_menu::NavigationMenuList`.
#[component]
pub fn NavigationMenuList(props: NavigationMenuListProps) -> Element {
    let merged_class = crate::utils::cn2(NAVIGATION_MENU_LIST_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "navigation-menu-list",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::navigation_menu::NavigationMenuList {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`NavigationMenuItem`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default)]
    pub open_on_hover: Option<bool>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Single list item inside [`NavigationMenuList`] wrapping `monoxus::navigation_menu::NavigationMenuItem`.
#[component]
pub fn NavigationMenuItem(props: NavigationMenuItemProps) -> Element {
    let merged_class = crate::utils::cn2(NAVIGATION_MENU_ITEM_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "navigation-menu-item",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::navigation_menu::NavigationMenuItem {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            open_on_hover: props.open_on_hover,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`NavigationMenuTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Interactive trigger button inside [`NavigationMenuItem`] with a trailing chevron icon.
#[component]
pub fn NavigationMenuTrigger(props: NavigationMenuTriggerProps) -> Element {
    let trigger_style = navigation_menu_trigger_style();
    let merged_class = crate::utils::cn([
        trigger_style.as_str(),
        "group",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "navigation-menu-trigger",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::navigation_menu::NavigationMenuTrigger {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            child: props.child,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
            " "
            crate::icons::ChevronDown {
                class: NAVIGATION_MENU_TRIGGER_ICON_CLASS,
                "aria-hidden": "true",
            }
        }
    }
}

/// Properties for [`NavigationMenuContent`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_focus_outside: Option<EventHandler<FocusOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    #[props(default)]
    pub escape_keydown_behavior: NavigationMenuOutsideBehavior,
    #[props(default)]
    pub interact_outside_behavior: NavigationMenuOutsideBehavior,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Panel content revealed when its parent [`NavigationMenuItem`] is active.
#[component]
pub fn NavigationMenuContent(props: NavigationMenuContentProps) -> Element {
    let merged_class =
        crate::utils::cn2(NAVIGATION_MENU_CONTENT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "navigation-menu-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::navigation_menu::NavigationMenuContent {
            id: props.id,
            class: merged_class,
            style: props.style,
            force_mount: props.force_mount,
            on_escape_key_down: props.on_escape_key_down,
            on_pointer_down_outside: props.on_pointer_down_outside,
            on_focus_outside: props.on_focus_outside,
            on_interact_outside: props.on_interact_outside,
            escape_keydown_behavior: props.escape_keydown_behavior,
            interact_outside_behavior: props.interact_outside_behavior,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`NavigationMenuViewport`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Shared animated viewport container for active [`NavigationMenuContent`] panels.
#[component]
pub fn NavigationMenuViewport(props: NavigationMenuViewportProps) -> Element {
    let wrapper_class = crate::utils::cn2(NAVIGATION_MENU_VIEWPORT_WRAPPER_CLASS, None);
    let merged_class =
        crate::utils::cn2(NAVIGATION_MENU_VIEWPORT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "navigation-menu-viewport",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        div {
            class: wrapper_class,
            monoxus::navigation_menu::NavigationMenuViewport {
                id: props.id,
                class: merged_class,
                style: props.style,
                force_mount: props.force_mount,
                child: props.child,
                on_mounted: props.on_mounted,
                attributes: attributes,
                {props.children}
            }
        }
    }
}

/// Properties for [`NavigationMenuLink`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuLinkProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub target: Option<String>,
    #[props(default, into)]
    pub rel: Option<String>,
    #[props(default = false)]
    pub active: bool,
    #[props(default)]
    pub on_select: Option<EventHandler<NavigationMenuLinkSelectEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Navigational anchor link inside [`NavigationMenuItem`] or [`NavigationMenuContent`].
///
/// Explicitly emits `data-active="true"` when `active` is `true`.
#[component]
pub fn NavigationMenuLink(props: NavigationMenuLinkProps) -> Element {
    let merged_class = crate::utils::cn2(NAVIGATION_MENU_LINK_BASE_CLASS, props.class.as_deref());
    let mut base = vec![Attribute::new(
        "data-slot",
        "navigation-menu-link",
        None,
        false,
    )];
    if props.active {
        base.push(Attribute::new("data-active", "true", None, false));
    }
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::navigation_menu::NavigationMenuLink {
            id: props.id,
            class: merged_class,
            style: props.style,
            href: props.href,
            target: props.target,
            rel: props.rel,
            active: props.active,
            on_select: props.on_select,
            child: props.child,
            on_click: props.on_click,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`NavigationMenuIndicator`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuIndicatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual diamond pointer highlighting the active [`NavigationMenuTrigger`].
#[component]
pub fn NavigationMenuIndicator(props: NavigationMenuIndicatorProps) -> Element {
    let merged_class =
        crate::utils::cn2(NAVIGATION_MENU_INDICATOR_BASE_CLASS, props.class.as_deref());
    let arrow_class = crate::utils::cn2(NAVIGATION_MENU_INDICATOR_ARROW_CLASS, None);
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "navigation-menu-indicator",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::navigation_menu::NavigationMenuIndicator {
            id: props.id,
            class: merged_class,
            style: props.style,
            force_mount: props.force_mount,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            div { class: arrow_class }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_menu_trigger_style_contains_expected_layout_tokens() {
        let style = navigation_menu_trigger_style();
        let tokens: Vec<&str> = style.split_whitespace().collect();
        assert!(tokens.contains(&"inline-flex"), "got: {style}");
        assert!(tokens.contains(&"items-center"), "got: {style}");
        assert!(tokens.contains(&"justify-center"), "got: {style}");
        assert!(tokens.contains(&"w-max"), "got: {style}");

        let content_tokens: Vec<&str> = NAVIGATION_MENU_CONTENT_BASE_CLASS
            .split_whitespace()
            .collect();
        assert!(
            content_tokens.contains(&"group-data-[viewport=false]/navigation-menu:z-50"),
            "NavigationMenuContent must layer viewport=false panels at z-50"
        );

        let viewport_tokens: Vec<&str> = NAVIGATION_MENU_VIEWPORT_BASE_CLASS
            .split_whitespace()
            .collect();
        assert!(
            viewport_tokens.contains(&"origin-top"),
            "NavigationMenuViewport must use valid Tailwind v4 origin-top"
        );
        assert!(
            !viewport_tokens.contains(&"origin-top-center"),
            "NavigationMenuViewport must not emit invalid origin-top-center"
        );
        assert!(
            viewport_tokens.contains(&"transition-[width,height,transform,opacity]"),
            "NavigationMenuViewport must transition width/height/transform/opacity"
        );
        assert!(
            viewport_tokens.contains(&"data-instant:transition-none"),
            "NavigationMenuViewport must suppress Frame-0 morph via data-instant:transition-none"
        );
        assert!(
            viewport_tokens.contains(&"data-starting-style:transform-[scale(0.9)]")
                && viewport_tokens.contains(&"data-starting-style:opacity-0")
                && viewport_tokens.contains(&"data-ending-style:transform-[scale(0.9)]")
                && viewport_tokens.contains(&"data-ending-style:opacity-0"),
            "NavigationMenuViewport must define starting/ending scale+opacity transition tokens"
        );
    }

    #[test]
    fn navigation_menu_trigger_chevron_emits_aria_hidden_true() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                NavigationMenu {
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: "docs",
                            NavigationMenuTrigger { "Docs" }
                        }
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let has_aria_hidden_true = mutations.edits.iter().any(|edit| {
            matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "aria-hidden" && val == "true"
            )
        });
        assert!(
            has_aria_hidden_true,
            "NavigationMenuTrigger ChevronDown must emit aria-hidden=\"true\""
        );
    }

    #[test]
    fn navigation_menu_mounts_and_emits_viewport_and_active_link_attrs() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured_root: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_active_link: Rc<RefCell<Vec<(String, String)>>> =
            Rc::new(RefCell::new(Vec::new()));
        let captured_inactive_link: Rc<RefCell<Vec<(String, String)>>> =
            Rc::new(RefCell::new(Vec::new()));

        let mut dom = VirtualDom::new_with_props(
            |(root_cap, active_cap, inactive_cap): (
                Rc<RefCell<Vec<(String, String)>>>,
                Rc<RefCell<Vec<(String, String)>>>,
                Rc<RefCell<Vec<(String, String)>>>,
            )| {
                rsx! {
                    NavigationMenu {
                        viewport: true,
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = root_cap.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! { nav { ..attrs } }
                        }),
                    }
                    NavigationMenu {
                        viewport: true,
                        NavigationMenuList {
                            NavigationMenuItem {
                                value: "docs",
                                NavigationMenuTrigger { "Docs" }
                                NavigationMenuContent {
                                    NavigationMenuLink {
                                        href: "/docs",
                                        "Introduction"
                                    }
                                }
                            }
                            NavigationMenuItem {
                                NavigationMenuLink {
                                    href: "/about",
                                    active: true,
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        let mut out = active_cap.borrow_mut();
                                        for attr in &attrs {
                                            if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                                out.push((attr.name.to_string(), val.clone()));
                                            }
                                        }
                                        rsx! { a { ..attrs, "About" } }
                                    }),
                                    "About"
                                }
                            }
                            NavigationMenuItem {
                                NavigationMenuLink {
                                    href: "/blog",
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        let mut out = inactive_cap.borrow_mut();
                                        for attr in &attrs {
                                            if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                                out.push((attr.name.to_string(), val.clone()));
                                            }
                                        }
                                        rsx! { a { ..attrs, "Blog" } }
                                    }),
                                    "Blog"
                                }
                            }
                            NavigationMenuIndicator {}
                        }
                    }
                }
            },
            (
                captured_root.clone(),
                captured_active_link.clone(),
                captured_inactive_link.clone(),
            ),
        );
        dom.rebuild_in_place();

        let root_attrs = captured_root.borrow();
        assert!(
            root_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "navigation-menu"),
            "expected data-slot=navigation-menu, got: {root_attrs:?}"
        );
        assert!(
            root_attrs
                .iter()
                .any(|(k, v)| k == "data-viewport" && v == "true"),
            "expected data-viewport=true, got: {root_attrs:?}"
        );

        let active_attrs = captured_active_link.borrow();
        assert!(
            active_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "navigation-menu-link"),
            "expected data-slot=navigation-menu-link, got: {active_attrs:?}"
        );
        assert!(
            active_attrs
                .iter()
                .any(|(k, v)| k == "data-active" && v == "true"),
            "expected data-active=true on active link, got: {active_attrs:?}"
        );

        let inactive_attrs = captured_inactive_link.borrow();
        assert!(
            !inactive_attrs
                .iter()
                .any(|(k, v)| k == "data-active" && v == "true"),
            "expected no data-active=true on inactive link, got: {inactive_attrs:?}"
        );
    }
}
