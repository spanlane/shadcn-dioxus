//! Navigation menu components wrapping `monoxus::navigation_menu` aligned 1:1
//! with upstream Base UI (`shadcn-ui/base/ui/navigation-menu.tsx`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::overlay::{
    FloatingCollisionAvoidance, FloatingPositionMethod, PlacementAlign, PlacementSide, PortalHost,
};
use monoxus::foundation::shared::{Direction, Orientation};
use monoxus::kernel::ChangeEvent;
use monoxus::navigation_menu::{
    EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent,
    NAVIGATION_MENU_DEFAULT_CLOSE_DELAY_MS, NAVIGATION_MENU_DEFAULT_DELAY_MS,
    NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS, NAVIGATION_MENU_LINK_DEFAULT_CLOSE_ON_CLICK,
    NavigationMenuLinkSelectEvent, PointerDownOutsideEvent,
};

pub use monoxus::foundation::overlay::{
    PlacementAlign as NavigationMenuAlign, PlacementSide as NavigationMenuSide,
};
pub use monoxus::navigation_menu::{
    NavigationMenuActivationMode, NavigationMenuChangeEventDetails, NavigationMenuOutsideBehavior,
};

/// Component-prefixed orientation alias for [`NavigationMenu`].
pub type NavigationMenuOrientation = Orientation;

const NAVIGATION_MENU_BASE_CLASS: &str = "cn-navigation-menu group/navigation-menu relative flex max-w-max flex-1 items-center justify-center";
const NAVIGATION_MENU_LIST_BASE_CLASS: &str =
    "cn-navigation-menu-list group flex flex-1 list-none items-center justify-center";
const NAVIGATION_MENU_ITEM_BASE_CLASS: &str = "cn-navigation-menu-item relative";
const NAVIGATION_MENU_TRIGGER_BASE_CLASS: &str = "cn-navigation-menu-trigger group/navigation-menu-trigger inline-flex h-9 w-max items-center justify-center outline-none disabled:pointer-events-none";
const NAVIGATION_MENU_TRIGGER_ICON_CLASS: &str = "cn-navigation-menu-trigger-icon";
const NAVIGATION_MENU_CONTENT_BASE_CLASS: &str = "cn-navigation-menu-content data-ending-style:data-[activation-direction=left]:translate-x-[50%] data-ending-style:data-[activation-direction=right]:translate-x-[-50%] data-starting-style:data-[activation-direction=left]:translate-x-[-50%] data-starting-style:data-[activation-direction=right]:translate-x-[50%] h-full w-auto [transition:opacity_175ms_ease,transform_350ms_cubic-bezier(0.22,1,0.36,1),translate_350ms_cubic-bezier(0.22,1,0.36,1)] data-ending-style:opacity-0 data-starting-style:opacity-0 **:data-[slot=navigation-menu-link]:focus:ring-0 **:data-[slot=navigation-menu-link]:focus:outline-none";
const NAVIGATION_MENU_POSITIONER_BASE_CLASS: &str = "cn-navigation-menu-positioner isolate z-50 h-(--positioner-height) w-(--positioner-width) max-w-(--available-width) transition-[top,left,right,bottom] duration-[0.35s] data-instant:transition-none before:absolute before:content-[''] data-[side=bottom]:before:h-2.5 data-[side=top]:before:bottom-[-10px] data-[side=top]:before:inset-x-0 data-[side=top]:before:h-2.5";
const NAVIGATION_MENU_POPUP_BASE_CLASS: &str = "cn-navigation-menu-popup data-ending-style:ease-[ease] relative h-(--popup-height) w-(--popup-width) origin-(--transform-origin) transition-[opacity,transform,width,height,scale,translate] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)]";
const NAVIGATION_MENU_POSITIONER_VIEWPORT_CLASS: &str = "relative size-full overflow-hidden";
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
    /// Preferred alignment forwarded to the auto-rendered [`NavigationMenuPositioner`].
    #[props(default = PlacementAlign::Start)]
    pub align: PlacementAlign,
    /// Optional portal host override forwarded to the auto-rendered [`NavigationMenuPositioner`].
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    /// Disables portal teleportation on the auto-rendered [`NavigationMenuPositioner`] when `true`.
    #[props(default = false)]
    pub portal_disabled: bool,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default)]
    pub on_value_change_event: Option<EventHandler<NavigationMenuChangeEventDetails>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub delay: Option<u64>,
    #[props(default = NAVIGATION_MENU_DEFAULT_DELAY_MS)]
    pub delay_duration: u64,
    #[props(default = NAVIGATION_MENU_DEFAULT_CLOSE_DELAY_MS)]
    pub close_delay: u64,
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
/// Automatically renders [`NavigationMenuPositioner`] (`Portal > Positioner > Popup > Viewport`)
/// aligned with `align` (defaults to [`PlacementAlign::Start`]).
#[component]
pub fn NavigationMenu(props: NavigationMenuProps) -> Element {
    let merged_class = crate::utils::cn2(NAVIGATION_MENU_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "navigation-menu",
            None,
            false,
        )],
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
            on_value_change_event: props.on_value_change_event,
            on_open_change_complete: props.on_open_change_complete,
            delay: props.delay,
            delay_duration: props.delay_duration,
            close_delay: props.close_delay,
            skip_delay_duration: props.skip_delay_duration,
            dir: props.dir,
            orientation: props.orientation,
            activation_mode: props.activation_mode,
            aria_label: props.aria_label,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
            NavigationMenuPositioner {
                align: props.align,
                portal_host: props.portal_host,
                portal_disabled: props.portal_disabled,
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
    pub keep_mounted: bool,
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
            keep_mounted: props.keep_mounted,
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

/// Properties for [`NavigationMenuPositioner`].
#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuPositionerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub anchor: Option<String>,
    #[props(default = FloatingPositionMethod::Absolute)]
    pub position_method: FloatingPositionMethod,
    #[props(default = PlacementSide::Bottom)]
    pub side: PlacementSide,
    #[props(default = 8.0)]
    pub side_offset: f32,
    #[props(default = PlacementAlign::Start)]
    pub align: PlacementAlign,
    #[props(default = 0.0)]
    pub align_offset: f32,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default = 5.0)]
    pub collision_padding: f32,
    #[props(default)]
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    #[props(default = 5.0)]
    pub arrow_padding: f32,
    #[props(default = false)]
    pub sticky: bool,
    #[props(default = false)]
    pub disable_anchor_tracking: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    #[props(default = false)]
    pub portal_disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Portaled floating positioner composing `Portal > Positioner > Popup > Viewport`.
#[component]
pub fn NavigationMenuPositioner(props: NavigationMenuPositionerProps) -> Element {
    let merged_class = crate::utils::cn2(
        NAVIGATION_MENU_POSITIONER_BASE_CLASS,
        props.class.as_deref(),
    );
    let positioner_attrs = merge_props(
        vec![Attribute::new(
            "data-slot",
            "navigation-menu-positioner",
            None,
            false,
        )],
        props.attributes,
    );
    let popup_attrs = vec![Attribute::new(
        "data-slot",
        "navigation-menu-popup",
        None,
        false,
    )];
    let viewport_attrs = vec![Attribute::new(
        "data-slot",
        "navigation-menu-viewport",
        None,
        false,
    )];

    rsx! {
        monoxus::navigation_menu::NavigationMenuPortal {
            keep_mounted: props.keep_mounted,
            host: props.portal_host,
            disabled: props.portal_disabled,
            monoxus::navigation_menu::NavigationMenuPositioner {
                id: props.id,
                class: merged_class,
                style: props.style,
                anchor: props.anchor,
                position_method: props.position_method,
                side: props.side,
                side_offset: props.side_offset,
                align: props.align,
                align_offset: props.align_offset,
                avoid_collisions: props.avoid_collisions,
                collision_boundary: props.collision_boundary,
                collision_padding: props.collision_padding,
                collision_avoidance: props.collision_avoidance,
                arrow_padding: props.arrow_padding,
                sticky: props.sticky,
                disable_anchor_tracking: props.disable_anchor_tracking,
                child: props.child,
                on_mounted: props.on_mounted,
                attributes: positioner_attrs,
                monoxus::navigation_menu::NavigationMenuPopup {
                    class: NAVIGATION_MENU_POPUP_BASE_CLASS,
                    attributes: popup_attrs,
                    monoxus::navigation_menu::NavigationMenuViewport {
                        class: NAVIGATION_MENU_POSITIONER_VIEWPORT_CLASS,
                        attributes: viewport_attrs,
                    }
                }
            }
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

/// Standalone inline viewport container for custom / nested [`NavigationMenuContent`] panels.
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
    #[props(default = NAVIGATION_MENU_LINK_DEFAULT_CLOSE_ON_CLICK)]
    pub close_on_click: bool,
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
/// Explicitly emits `data-active="true"` when `active` is `true` per ratified `NM-D1`
/// so all 8 style sheets (`data-[active=true]:*` and `data-active:*`) match uniformly.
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
            close_on_click: props.close_on_click,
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

pub use self::{
    NavigationMenu as Root,
    NavigationMenuProps as RootProps,
    NavigationMenuList as List,
    NavigationMenuListProps as ListProps,
    NavigationMenuItem as Item,
    NavigationMenuItemProps as ItemProps,
    NavigationMenuTrigger as Trigger,
    NavigationMenuTriggerProps as TriggerProps,
    NavigationMenuContent as Content,
    NavigationMenuContentProps as ContentProps,
    NavigationMenuPositioner as Positioner,
    NavigationMenuPositionerProps as PositionerProps,
    NavigationMenuViewport as Viewport,
    NavigationMenuViewportProps as ViewportProps,
    NavigationMenuLink as Link,
    NavigationMenuLinkProps as LinkProps,
    NavigationMenuIndicator as Indicator,
    NavigationMenuIndicatorProps as IndicatorProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_menu_base_ui_classes_match_contract() {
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
            content_tokens.contains(&"cn-navigation-menu-content"),
            "NavigationMenuContent must include cn-navigation-menu-content"
        );
        assert!(
            content_tokens.contains(&"data-starting-style:opacity-0")
                && content_tokens.contains(&"data-ending-style:opacity-0"),
            "NavigationMenuContent must include data-starting-style/data-ending-style opacity"
        );
        assert!(
            NAVIGATION_MENU_CONTENT_BASE_CLASS.contains("data-[activation-direction=left]")
                && NAVIGATION_MENU_CONTENT_BASE_CLASS.contains("data-[activation-direction=right]"),
            "NavigationMenuContent must include data-activation-direction slide tokens"
        );

        let positioner_tokens: Vec<&str> = NAVIGATION_MENU_POSITIONER_BASE_CLASS
            .split_whitespace()
            .collect();
        assert!(positioner_tokens.contains(&"cn-navigation-menu-positioner"));
        assert!(positioner_tokens.contains(&"h-(--positioner-height)"));
        assert!(positioner_tokens.contains(&"w-(--positioner-width)"));
        assert!(positioner_tokens.contains(&"max-w-(--available-width)"));
        assert!(positioner_tokens.contains(&"data-instant:transition-none"));

        let popup_tokens: Vec<&str> = NAVIGATION_MENU_POPUP_BASE_CLASS
            .split_whitespace()
            .collect();
        assert!(popup_tokens.contains(&"cn-navigation-menu-popup"));
        assert!(popup_tokens.contains(&"h-(--popup-height)"));
        assert!(popup_tokens.contains(&"w-(--popup-width)"));
        assert!(popup_tokens.contains(&"origin-(--transform-origin)"));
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
    fn navigation_menu_mounts_positioner_and_preserves_nm_d1_active_link_attrs() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured_root: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_active_link: Rc<RefCell<Vec<(String, String)>>> =
            Rc::new(RefCell::new(Vec::new()));
        let captured_inactive_link: Rc<RefCell<Vec<(String, String)>>> =
            Rc::new(RefCell::new(Vec::new()));

        type AttrLog = Rc<RefCell<Vec<(String, String)>>>;
        let mut dom = VirtualDom::new_with_props(
            |(root_cap, active_cap, inactive_cap): (AttrLog, AttrLog, AttrLog)| {
                rsx! {
                    NavigationMenu {
                        align: PlacementAlign::End,
                        portal_disabled: true,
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
                        default_value: "docs",
                        portal_disabled: true,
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
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let root_attrs = captured_root.borrow();
        assert!(
            root_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "navigation-menu"),
            "expected data-slot=navigation-menu, got: {root_attrs:?}"
        );

        let has_positioner_slot = mutations.edits.iter().any(|edit| {
            matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-slot" && val == "navigation-menu-positioner"
            )
        });
        let has_popup_slot = mutations.edits.iter().any(|edit| {
            matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-slot" && val == "navigation-menu-popup"
            )
        });
        assert!(
            has_positioner_slot && has_popup_slot,
            "open NavigationMenu must mount auto-rendered Positioner > Popup > Viewport"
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
            "expected data-active=true on active link per NM-D1, got: {active_attrs:?}"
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
