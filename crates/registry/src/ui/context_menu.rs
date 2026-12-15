//! Context menu components wrapping `monoxus::context_menu`.

use dioxus::prelude::*;
use monoxus::context_menu::{
    CheckedState, MenuOutsideEvent, MenuPreventableEvent, MenuSelectEvent,
};
use monoxus::foundation::compose::{FloatingContentChildProps, merge_props};
use monoxus::foundation::overlay::{
    DismissBehavior, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
use monoxus::foundation::shared::Direction;

/// Placement side for [`ContextMenuContent`] and [`ContextMenuSubContent`].
pub type ContextMenuSide = PlacementSide;

/// Placement alignment for [`ContextMenuContent`] and [`ContextMenuSubContent`].
pub type ContextMenuAlign = PlacementAlign;

pub use shadcn_core::variants::ContextMenuItemVariant;

const CONTEXT_MENU_TRIGGER_BASE_CLASS: &str = "cn-context-menu-trigger select-none";
const CONTEXT_MENU_CONTENT_BASE_CLASS: &str = "cn-context-menu-content cn-menu-target cn-menu-translucent z-50 max-h-(--radix-context-menu-content-available-height) origin-(--radix-context-menu-content-transform-origin) overflow-x-hidden overflow-y-auto";
const CONTEXT_MENU_ITEM_BASE_CLASS: &str = "cn-context-menu-item group/context-menu-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const CONTEXT_MENU_SUB_TRIGGER_BASE_CLASS: &str = "cn-context-menu-sub-trigger flex cursor-default items-center outline-hidden select-none [&_svg]:pointer-events-none [&_svg]:shrink-0";
const CONTEXT_MENU_SUB_TRIGGER_ICON_CLASS: &str = "cn-rtl-flip ms-auto";
const CONTEXT_MENU_SUB_CONTENT_BASE_CLASS: &str = "cn-context-menu-sub-content cn-menu-target cn-menu-translucent z-50 origin-(--radix-context-menu-content-transform-origin) overflow-hidden";
const CONTEXT_MENU_CHECKBOX_ITEM_BASE_CLASS: &str = "cn-context-menu-checkbox-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const CONTEXT_MENU_RADIO_ITEM_BASE_CLASS: &str = "cn-context-menu-radio-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const CONTEXT_MENU_ITEM_INDICATOR_CLASS: &str =
    "cn-context-menu-item-indicator pointer-events-none";
const CONTEXT_MENU_LABEL_BASE_CLASS: &str = "cn-context-menu-label";
const CONTEXT_MENU_SEPARATOR_BASE_CLASS: &str = "cn-context-menu-separator";
const CONTEXT_MENU_SHORTCUT_BASE_CLASS: &str = "cn-context-menu-shortcut";

/// Properties for [`ContextMenu`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuProps {
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default = true)]
    pub modal: bool,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default)]
    pub submenu_open_delay_ms: Option<u64>,
    #[props(default)]
    pub children: Element,
}

/// Root provider managing context menu open state, modality, and keyboard focus.
#[component]
pub fn ContextMenu(props: ContextMenuProps) -> Element {
    rsx! {
        monoxus::context_menu::ContextMenuRoot {
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_complete: props.on_open_change_complete,
            modal: props.modal,
            dir: props.dir,
            loop_focus: props.loop_focus,
            submenu_open_delay_ms: props.submenu_open_delay_ms,
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Interactive region opening an enclosing [`ContextMenu`] on right-click or long-press.
#[component]
pub fn ContextMenuTrigger(props: ContextMenuTriggerProps) -> Element {
    let merged_class = crate::utils::cn2(CONTEXT_MENU_TRIGGER_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "context-menu-trigger",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::context_menu::ContextMenuTrigger {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Semantic `role="group"` container for related context menu items.
#[component]
pub fn ContextMenuGroup(props: ContextMenuGroupProps) -> Element {
    let merged_class = props
        .class
        .as_deref()
        .map(|c| crate::utils::cn([c]))
        .filter(|c| !c.is_empty());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "context-menu-group",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::context_menu::ContextMenuGroup {
            id: props.id,
            class: merged_class,
            style: props.style,
            aria_labelledby: props.aria_labelledby,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuPortal`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub children: Element,
}

/// Portal mounting floating context menu surfaces into a [`PortalHost`].
#[component]
pub fn ContextMenuPortal(props: ContextMenuPortalProps) -> Element {
    rsx! {
        monoxus::context_menu::ContextMenuPortal {
            host: props.host,
            disabled: props.disabled,
            force_mount: props.force_mount,
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuSub`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuSubProps {
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub open_delay_ms: Option<u64>,
    #[props(default)]
    pub children: Element,
}

/// Nested submenu state container inside [`ContextMenuContent`].
#[component]
pub fn ContextMenuSub(props: ContextMenuSubProps) -> Element {
    rsx! {
        monoxus::context_menu::ContextMenuSub {
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            open_delay_ms: props.open_delay_ms,
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuRadioGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuRadioGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Exclusive single-selection radio group inside [`ContextMenuContent`].
#[component]
pub fn ContextMenuRadioGroup(props: ContextMenuRadioGroupProps) -> Element {
    let merged_class = props
        .class
        .as_deref()
        .map(|c| crate::utils::cn([c]))
        .filter(|c| !c.is_empty());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "context-menu-radio-group",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::context_menu::ContextMenuRadioGroup {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            aria_labelledby: props.aria_labelledby,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuContent`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub side: Option<ContextMenuSide>,
    #[props(default)]
    pub align: Option<ContextMenuAlign>,
    #[props(default)]
    pub side_offset: Option<f32>,
    #[props(default)]
    pub align_offset: Option<f32>,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default = 0.0)]
    pub collision_padding: f32,
    #[props(default = 0.0)]
    pub arrow_padding: f32,
    #[props(default = StickyStrategy::Partial)]
    pub sticky: StickyStrategy,
    #[props(default = false)]
    pub hide_when_detached: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub escape_key_down_behavior: DismissBehavior,
    #[props(default)]
    pub interact_outside_behavior: DismissBehavior,
    #[props(default)]
    pub loop_focus: Option<bool>,
    #[props(default = false)]
    pub prevent_scroll: bool,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_focus_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    #[props(default = false)]
    pub portal_disabled: bool,
    #[props(default)]
    pub child: Option<Callback<FloatingContentChildProps, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Portaled floating menu panel for [`ContextMenu`].
#[component]
pub fn ContextMenuContent(props: ContextMenuContentProps) -> Element {
    let merged_class = crate::utils::cn2(CONTEXT_MENU_CONTENT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "context-menu-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::context_menu::ContextMenuPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::context_menu::ContextMenuContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                custom_anchor: props.custom_anchor,
                side: props.side,
                align: props.align,
                side_offset: props.side_offset,
                align_offset: props.align_offset,
                avoid_collisions: props.avoid_collisions,
                collision_padding: props.collision_padding,
                arrow_padding: props.arrow_padding,
                sticky: props.sticky,
                hide_when_detached: props.hide_when_detached,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                escape_key_down_behavior: props.escape_key_down_behavior,
                interact_outside_behavior: props.interact_outside_behavior,
                loop_focus: props.loop_focus,
                prevent_scroll: props.prevent_scroll,
                dir: props.dir,
                on_escape_key_down: props.on_escape_key_down,
                on_pointer_down_outside: props.on_pointer_down_outside,
                on_focus_outside: props.on_focus_outside,
                on_interact_outside: props.on_interact_outside,
                on_open_auto_focus: props.on_open_auto_focus,
                on_close_auto_focus: props.on_close_auto_focus,
                on_key_down: props.on_key_down,
                child: props.child,
                attributes: attributes,
                {props.children}
            }
        }
    }
}

/// Properties for [`ContextMenuItem`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub inset: bool,
    #[props(default)]
    pub variant: ContextMenuItemVariant,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub text_value: Option<String>,
    #[props(default = true)]
    pub close_on_select: bool,
    #[props(default)]
    pub on_select: Option<EventHandler<MenuSelectEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Actionable item inside [`ContextMenuContent`].
#[component]
pub fn ContextMenuItem(props: ContextMenuItemProps) -> Element {
    let merged_class = crate::utils::cn2(CONTEXT_MENU_ITEM_BASE_CLASS, props.class.as_deref());
    let mut base_attrs = vec![
        Attribute::new("data-slot", "context-menu-item", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
    ];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::context_menu::ContextMenuItem {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            text_value: props.text_value,
            close_on_select: props.close_on_select,
            on_select: props.on_select,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuSubTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuSubTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub inset: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub text_value: Option<String>,
    #[props(default)]
    pub open_delay_ms: Option<u64>,
    #[props(default)]
    pub on_select: Option<EventHandler<MenuSelectEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Trigger item opening an enclosing [`ContextMenuSub`] with a trailing chevron.
#[component]
pub fn ContextMenuSubTrigger(props: ContextMenuSubTriggerProps) -> Element {
    let merged_class =
        crate::utils::cn2(CONTEXT_MENU_SUB_TRIGGER_BASE_CLASS, props.class.as_deref());
    let mut base_attrs = vec![Attribute::new(
        "data-slot",
        "context-menu-sub-trigger",
        None,
        false,
    )];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::context_menu::ContextMenuSubTrigger {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            text_value: props.text_value,
            open_delay_ms: props.open_delay_ms,
            on_select: props.on_select,
            child: props.child,
            attributes: attributes,
            {props.children}
            crate::icons::ChevronRight {
                class: CONTEXT_MENU_SUB_TRIGGER_ICON_CLASS,
            }
        }
    }
}

/// Properties for [`ContextMenuSubContent`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuSubContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub side: Option<ContextMenuSide>,
    #[props(default)]
    pub align: Option<ContextMenuAlign>,
    #[props(default)]
    pub side_offset: Option<f32>,
    #[props(default)]
    pub align_offset: Option<f32>,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default = 0.0)]
    pub collision_padding: f32,
    #[props(default = 0.0)]
    pub arrow_padding: f32,
    #[props(default = StickyStrategy::Partial)]
    pub sticky: StickyStrategy,
    #[props(default = false)]
    pub hide_when_detached: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub escape_key_down_behavior: DismissBehavior,
    #[props(default)]
    pub loop_focus: Option<bool>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    #[props(default = false)]
    pub portal_disabled: bool,
    #[props(default)]
    pub child: Option<Callback<FloatingContentChildProps, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Floating submenu content panel anchored to [`ContextMenuSubTrigger`].
#[component]
pub fn ContextMenuSubContent(props: ContextMenuSubContentProps) -> Element {
    let merged_class =
        crate::utils::cn2(CONTEXT_MENU_SUB_CONTENT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "context-menu-sub-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::context_menu::ContextMenuPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::context_menu::ContextMenuSubContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                custom_anchor: props.custom_anchor,
                side: props.side,
                align: props.align,
                side_offset: props.side_offset,
                align_offset: props.align_offset,
                avoid_collisions: props.avoid_collisions,
                collision_padding: props.collision_padding,
                arrow_padding: props.arrow_padding,
                sticky: props.sticky,
                hide_when_detached: props.hide_when_detached,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                escape_key_down_behavior: props.escape_key_down_behavior,
                loop_focus: props.loop_focus,
                on_escape_key_down: props.on_escape_key_down,
                on_key_down: props.on_key_down,
                child: props.child,
                attributes: attributes,
                {props.children}
            }
        }
    }
}

/// Properties for [`ContextMenuCheckboxItem`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuCheckboxItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default)]
    pub checked: Option<CheckedState>,
    #[props(default = CheckedState::Unchecked)]
    pub default_checked: CheckedState,
    #[props(default)]
    pub on_checked_change: Option<EventHandler<CheckedState>>,
    #[props(default = false)]
    pub inset: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub text_value: Option<String>,
    #[props(default = true)]
    pub close_on_select: bool,
    #[props(default)]
    pub on_select: Option<EventHandler<MenuSelectEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Checkable menu item inside [`ContextMenuContent`] with a trailing check indicator.
#[component]
pub fn ContextMenuCheckboxItem(props: ContextMenuCheckboxItemProps) -> Element {
    let merged_class = crate::utils::cn2(
        CONTEXT_MENU_CHECKBOX_ITEM_BASE_CLASS,
        props.class.as_deref(),
    );
    let mut base_attrs = vec![Attribute::new(
        "data-slot",
        "context-menu-checkbox-item",
        None,
        false,
    )];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::context_menu::ContextMenuCheckboxItem {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            checked: props.checked,
            default_checked: props.default_checked,
            on_checked_change: props.on_checked_change,
            disabled: props.disabled,
            text_value: props.text_value,
            close_on_select: props.close_on_select,
            on_select: props.on_select,
            child: props.child,
            attributes: attributes,
            span {
                class: CONTEXT_MENU_ITEM_INDICATOR_CLASS,
                monoxus::context_menu::ContextMenuItemIndicator {
                    crate::icons::Check {}
                }
            }
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuRadioItem`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuRadioItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub inset: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub text_value: Option<String>,
    #[props(default = true)]
    pub close_on_select: bool,
    #[props(default)]
    pub on_select: Option<EventHandler<MenuSelectEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Exclusive selection radio item inside [`ContextMenuRadioGroup`].
#[component]
pub fn ContextMenuRadioItem(props: ContextMenuRadioItemProps) -> Element {
    let merged_class =
        crate::utils::cn2(CONTEXT_MENU_RADIO_ITEM_BASE_CLASS, props.class.as_deref());
    let mut base_attrs = vec![Attribute::new(
        "data-slot",
        "context-menu-radio-item",
        None,
        false,
    )];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::context_menu::ContextMenuRadioItem {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            disabled: props.disabled,
            text_value: props.text_value,
            close_on_select: props.close_on_select,
            on_select: props.on_select,
            child: props.child,
            attributes: attributes,
            span {
                class: CONTEXT_MENU_ITEM_INDICATOR_CLASS,
                monoxus::context_menu::ContextMenuItemIndicator {
                    crate::icons::Check {}
                }
            }
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuLabelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub inset: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Non-interactive section label inside [`ContextMenuContent`].
#[component]
pub fn ContextMenuLabel(props: ContextMenuLabelProps) -> Element {
    let merged_class = crate::utils::cn2(CONTEXT_MENU_LABEL_BASE_CLASS, props.class.as_deref());
    let mut base_attrs = vec![Attribute::new(
        "data-slot",
        "context-menu-label",
        None,
        false,
    )];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::context_menu::ContextMenuLabel {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ContextMenuSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuSeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual divider between menu sections in [`ContextMenuContent`].
#[component]
pub fn ContextMenuSeparator(props: ContextMenuSeparatorProps) -> Element {
    let merged_class = crate::utils::cn2(CONTEXT_MENU_SEPARATOR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "context-menu-separator",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::context_menu::ContextMenuSeparator {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`ContextMenuShortcut`].
#[derive(Clone, PartialEq, Props)]
pub struct ContextMenuShortcutProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Right-aligned keyboard shortcut hint inside a [`ContextMenuItem`].
#[component]
pub fn ContextMenuShortcut(props: ContextMenuShortcutProps) -> Element {
    let merged_class = crate::utils::cn2(CONTEXT_MENU_SHORTCUT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "context-menu-shortcut",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        span {
            class: "{merged_class}",
            ..attributes,
            {props.children}
        }
    }
}

pub use self::{
    ContextMenu as Root,
    ContextMenuProps as RootProps,
    ContextMenuTrigger as Trigger,
    ContextMenuTriggerProps as TriggerProps,
    ContextMenuGroup as Group,
    ContextMenuGroupProps as GroupProps,
    ContextMenuPortal as Portal,
    ContextMenuPortalProps as PortalProps,
    ContextMenuSub as Sub,
    ContextMenuSubProps as SubProps,
    ContextMenuRadioGroup as RadioGroup,
    ContextMenuRadioGroupProps as RadioGroupProps,
    ContextMenuContent as Content,
    ContextMenuContentProps as ContentProps,
    ContextMenuItem as Item,
    ContextMenuItemProps as ItemProps,
    ContextMenuSubTrigger as SubTrigger,
    ContextMenuSubTriggerProps as SubTriggerProps,
    ContextMenuSubContent as SubContent,
    ContextMenuSubContentProps as SubContentProps,
    ContextMenuCheckboxItem as CheckboxItem,
    ContextMenuCheckboxItemProps as CheckboxItemProps,
    ContextMenuRadioItem as RadioItem,
    ContextMenuRadioItemProps as RadioItemProps,
    ContextMenuLabel as Label,
    ContextMenuLabelProps as LabelProps,
    ContextMenuSeparator as Separator,
    ContextMenuSeparatorProps as SeparatorProps,
    ContextMenuShortcut as Shortcut,
    ContextMenuShortcutProps as ShortcutProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_menu_markers_and_variants_match_contract() {
        assert_eq!(ContextMenuItemVariant::Default.as_str(), "default");
        assert_eq!(ContextMenuItemVariant::Destructive.as_str(), "destructive");

        let content_tokens: Vec<&str> =
            CONTEXT_MENU_CONTENT_BASE_CLASS.split_whitespace().collect();
        assert!(content_tokens.contains(&"cn-menu-target"));
        assert!(content_tokens.contains(&"cn-menu-translucent"));

        let sub_content_tokens: Vec<&str> = CONTEXT_MENU_SUB_CONTENT_BASE_CLASS
            .split_whitespace()
            .collect();
        assert!(sub_content_tokens.contains(&"cn-menu-target"));
        assert!(sub_content_tokens.contains(&"cn-menu-translucent"));

        let icon_tokens: Vec<&str> = CONTEXT_MENU_SUB_TRIGGER_ICON_CLASS
            .split_whitespace()
            .collect();
        assert!(icon_tokens.contains(&"cn-rtl-flip"));
        assert!(icon_tokens.contains(&"ms-auto"));
    }

    #[test]
    fn context_menu_omits_data_inset_when_false_and_emits_true_when_enabled() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let plain_attrs: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let inset_attrs: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let plain_cap = plain_attrs.clone();
        let inset_cap = inset_attrs.clone();

        type AttrLog = Rc<RefCell<Vec<(String, String)>>>;
        let mut dom = VirtualDom::new_with_props(
            |(plain_out, inset_out): (AttrLog, AttrLog)| {
                rsx! {
                    ContextMenu {
                        default_open: true,
                        ContextMenuTrigger { "Right click here" }
                        ContextMenuContent {
                            portal_disabled: true,
                            ContextMenuLabel { "Actions" }
                            ContextMenuGroup {
                                ContextMenuItem {
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        let mut out = plain_out.borrow_mut();
                                        for attr in &attrs {
                                            if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                                out.push((attr.name.to_string(), val.clone()));
                                            }
                                        }
                                        rsx! { div { ..attrs } }
                                    }),
                                    "Back"
                                    ContextMenuShortcut { "⌘[" }
                                }
                                ContextMenuItem {
                                    inset: true,
                                    variant: ContextMenuItemVariant::Destructive,
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        let mut out = inset_out.borrow_mut();
                                        for attr in &attrs {
                                            if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                                out.push((attr.name.to_string(), val.clone()));
                                            }
                                        }
                                        rsx! { div { ..attrs } }
                                    }),
                                    "Delete"
                                }
                            }
                            ContextMenuSeparator {}
                            ContextMenuCheckboxItem {
                                default_checked: CheckedState::Checked,
                                "Show Bookmarks"
                            }
                            ContextMenuRadioGroup {
                                default_value: "pedro",
                                ContextMenuRadioItem { value: "pedro", "Pedro Duarte" }
                            }
                            ContextMenuSub {
                                ContextMenuSubTrigger { "More Tools" }
                                ContextMenuSubContent {
                                    ContextMenuItem { "Save Page As..." }
                                }
                            }
                        }
                    }
                }
            },
            (plain_cap, inset_cap),
        );
        dom.rebuild_in_place();

        let plain = plain_attrs.borrow();
        assert!(
            plain
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "context-menu-item"),
            "expected data-slot=context-menu-item, got: {plain:?}"
        );
        assert!(
            !plain.iter().any(|(k, _)| k == "data-inset"),
            "data-inset must be omitted when inset == false, got: {plain:?}"
        );

        let inset = inset_attrs.borrow();
        assert!(
            inset.iter().any(|(k, v)| k == "data-inset" && v == "true"),
            "expected data-inset=true when inset == true, got: {inset:?}"
        );
        assert!(
            inset
                .iter()
                .any(|(k, v)| k == "data-variant" && v == "destructive"),
            "expected data-variant=destructive, got: {inset:?}"
        );
    }
}
