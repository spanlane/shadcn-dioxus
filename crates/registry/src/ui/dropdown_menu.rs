//! Dropdown menu components wrapping `monoxus::dropdown_menu`.

use dioxus::prelude::*;
use monoxus::dropdown_menu::{
    CheckedState, MenuOutsideEvent, MenuPreventableEvent, MenuSelectEvent,
};
use monoxus::foundation::compose::{FloatingContentChildProps, merge_props};
use monoxus::foundation::overlay::{
    DismissBehavior, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
use monoxus::foundation::shared::Direction;

/// Placement side for [`DropdownMenuContent`] and [`DropdownMenuSubContent`].
pub type DropdownMenuSide = PlacementSide;

/// Placement alignment for [`DropdownMenuContent`] and [`DropdownMenuSubContent`].
pub type DropdownMenuAlign = PlacementAlign;

pub use shadcn_core::variants::DropdownMenuItemVariant;

const DROPDOWN_MENU_CONTENT_BASE_CLASS: &str = "cn-dropdown-menu-content cn-menu-target cn-menu-translucent z-50 max-h-(--radix-dropdown-menu-content-available-height) min-w-(--radix-dropdown-menu-trigger-width) origin-(--radix-dropdown-menu-content-transform-origin) overflow-x-hidden overflow-y-auto data-closed:overflow-hidden";
const DROPDOWN_MENU_ITEM_BASE_CLASS: &str = "cn-dropdown-menu-item group/dropdown-menu-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const DROPDOWN_MENU_CHECKBOX_ITEM_BASE_CLASS: &str = "cn-dropdown-menu-checkbox-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const DROPDOWN_MENU_RADIO_ITEM_BASE_CLASS: &str = "cn-dropdown-menu-radio-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const DROPDOWN_MENU_ITEM_INDICATOR_CLASS: &str =
    "cn-dropdown-menu-item-indicator pointer-events-none";
const DROPDOWN_MENU_LABEL_BASE_CLASS: &str = "cn-dropdown-menu-label";
const DROPDOWN_MENU_SEPARATOR_BASE_CLASS: &str = "cn-dropdown-menu-separator";
const DROPDOWN_MENU_SHORTCUT_BASE_CLASS: &str = "cn-dropdown-menu-shortcut";
const DROPDOWN_MENU_SUB_TRIGGER_BASE_CLASS: &str = "cn-dropdown-menu-sub-trigger flex cursor-default items-center outline-hidden select-none [&_svg]:pointer-events-none [&_svg]:shrink-0";
const DROPDOWN_MENU_SUB_TRIGGER_ICON_CLASS: &str = "cn-rtl-flip ms-auto";
const DROPDOWN_MENU_SUB_CONTENT_BASE_CLASS: &str = "cn-dropdown-menu-sub-content cn-menu-target cn-menu-translucent z-50 origin-(--radix-dropdown-menu-content-transform-origin) overflow-hidden";

/// Properties for [`DropdownMenu`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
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

/// Root provider managing dropdown menu open state, modality, and keyboard focus.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps) -> Element {
    rsx! {
        monoxus::dropdown_menu::DropdownMenuRoot {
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

/// Properties for [`DropdownMenuPortal`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub children: Element,
}

/// Portal mounting floating dropdown menu surfaces into a [`PortalHost`].
#[component]
pub fn DropdownMenuPortal(props: DropdownMenuPortalProps) -> Element {
    rsx! {
        monoxus::dropdown_menu::DropdownMenuPortal {
            host: props.host,
            disabled: props.disabled,
            force_mount: props.force_mount,
            {props.children}
        }
    }
}

/// Properties for [`DropdownMenuTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuTriggerProps {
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

/// Interactive button toggling an enclosing [`DropdownMenu`].
#[component]
pub fn DropdownMenuTrigger(props: DropdownMenuTriggerProps) -> Element {
    let merged_class = props
        .class
        .as_deref()
        .map(|c| crate::utils::cn([c]))
        .filter(|c| !c.is_empty());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "dropdown-menu-trigger",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::dropdown_menu::DropdownMenuTrigger {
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

/// Properties for [`DropdownMenuContent`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub side: Option<DropdownMenuSide>,
    #[props(default = PlacementAlign::Start)]
    pub align: DropdownMenuAlign,
    #[props(default = 4.0)]
    pub side_offset: f32,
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

/// Portaled floating menu panel for [`DropdownMenu`].
#[component]
pub fn DropdownMenuContent(props: DropdownMenuContentProps) -> Element {
    let merged_class = crate::utils::cn2(DROPDOWN_MENU_CONTENT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "dropdown-menu-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::dropdown_menu::DropdownMenuPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::dropdown_menu::DropdownMenuContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                custom_anchor: props.custom_anchor,
                side: props.side,
                align: Some(props.align),
                side_offset: Some(props.side_offset),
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

/// Properties for [`DropdownMenuGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuGroupProps {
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

/// Semantic `role="group"` container for related dropdown menu items.
#[component]
pub fn DropdownMenuGroup(props: DropdownMenuGroupProps) -> Element {
    let merged_class = props
        .class
        .as_deref()
        .map(|c| crate::utils::cn([c]))
        .filter(|c| !c.is_empty());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "dropdown-menu-group",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::dropdown_menu::DropdownMenuGroup {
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

/// Properties for [`DropdownMenuItem`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub inset: bool,
    #[props(default)]
    pub variant: DropdownMenuItemVariant,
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

/// Actionable item inside [`DropdownMenuContent`].
#[component]
pub fn DropdownMenuItem(props: DropdownMenuItemProps) -> Element {
    let merged_class = crate::utils::cn2(DROPDOWN_MENU_ITEM_BASE_CLASS, props.class.as_deref());
    let mut base_attrs = vec![
        Attribute::new("data-slot", "dropdown-menu-item", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
    ];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::dropdown_menu::DropdownMenuItem {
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

/// Properties for [`DropdownMenuCheckboxItem`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuCheckboxItemProps {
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

/// Checkable menu item inside [`DropdownMenuContent`] with a trailing check indicator.
#[component]
pub fn DropdownMenuCheckboxItem(props: DropdownMenuCheckboxItemProps) -> Element {
    let merged_class = crate::utils::cn2(
        DROPDOWN_MENU_CHECKBOX_ITEM_BASE_CLASS,
        props.class.as_deref(),
    );
    let mut base_attrs = vec![Attribute::new(
        "data-slot",
        "dropdown-menu-checkbox-item",
        None,
        false,
    )];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::dropdown_menu::DropdownMenuCheckboxItem {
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
                class: DROPDOWN_MENU_ITEM_INDICATOR_CLASS,
                "data-slot": "dropdown-menu-checkbox-item-indicator",
                monoxus::dropdown_menu::DropdownMenuItemIndicator {
                    crate::icons::Check {}
                }
            }
            {props.children}
        }
    }
}

/// Properties for [`DropdownMenuRadioGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuRadioGroupProps {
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

/// Exclusive single-selection radio group inside [`DropdownMenuContent`].
#[component]
pub fn DropdownMenuRadioGroup(props: DropdownMenuRadioGroupProps) -> Element {
    let merged_class = props
        .class
        .as_deref()
        .map(|c| crate::utils::cn([c]))
        .filter(|c| !c.is_empty());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "dropdown-menu-radio-group",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::dropdown_menu::DropdownMenuRadioGroup {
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

/// Properties for [`DropdownMenuRadioItem`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuRadioItemProps {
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

/// Exclusive selection radio item inside [`DropdownMenuRadioGroup`].
#[component]
pub fn DropdownMenuRadioItem(props: DropdownMenuRadioItemProps) -> Element {
    let merged_class =
        crate::utils::cn2(DROPDOWN_MENU_RADIO_ITEM_BASE_CLASS, props.class.as_deref());
    let mut base_attrs = vec![Attribute::new(
        "data-slot",
        "dropdown-menu-radio-item",
        None,
        false,
    )];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::dropdown_menu::DropdownMenuRadioItem {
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
                class: DROPDOWN_MENU_ITEM_INDICATOR_CLASS,
                "data-slot": "dropdown-menu-radio-item-indicator",
                monoxus::dropdown_menu::DropdownMenuItemIndicator {
                    crate::icons::Check {}
                }
            }
            {props.children}
        }
    }
}

/// Properties for [`DropdownMenuLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuLabelProps {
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

/// Non-interactive section label inside [`DropdownMenuContent`].
#[component]
pub fn DropdownMenuLabel(props: DropdownMenuLabelProps) -> Element {
    let merged_class = crate::utils::cn2(DROPDOWN_MENU_LABEL_BASE_CLASS, props.class.as_deref());
    let mut base_attrs = vec![Attribute::new(
        "data-slot",
        "dropdown-menu-label",
        None,
        false,
    )];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::dropdown_menu::DropdownMenuLabel {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`DropdownMenuSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuSeparatorProps {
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

/// Visual divider between menu sections in [`DropdownMenuContent`].
#[component]
pub fn DropdownMenuSeparator(props: DropdownMenuSeparatorProps) -> Element {
    let merged_class =
        crate::utils::cn2(DROPDOWN_MENU_SEPARATOR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "dropdown-menu-separator",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::dropdown_menu::DropdownMenuSeparator {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`DropdownMenuShortcut`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuShortcutProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Right-aligned keyboard shortcut hint inside a [`DropdownMenuItem`].
#[component]
pub fn DropdownMenuShortcut(props: DropdownMenuShortcutProps) -> Element {
    let merged_class = crate::utils::cn2(DROPDOWN_MENU_SHORTCUT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "dropdown-menu-shortcut",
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

/// Properties for [`DropdownMenuSub`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuSubProps {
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

/// Nested submenu state container inside [`DropdownMenuContent`].
#[component]
pub fn DropdownMenuSub(props: DropdownMenuSubProps) -> Element {
    rsx! {
        monoxus::dropdown_menu::DropdownMenuSub {
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            open_delay_ms: props.open_delay_ms,
            {props.children}
        }
    }
}

/// Properties for [`DropdownMenuSubTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuSubTriggerProps {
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

/// Trigger item opening an enclosing [`DropdownMenuSub`] with a trailing chevron.
#[component]
pub fn DropdownMenuSubTrigger(props: DropdownMenuSubTriggerProps) -> Element {
    let merged_class =
        crate::utils::cn2(DROPDOWN_MENU_SUB_TRIGGER_BASE_CLASS, props.class.as_deref());
    let mut base_attrs = vec![Attribute::new(
        "data-slot",
        "dropdown-menu-sub-trigger",
        None,
        false,
    )];
    if props.inset {
        base_attrs.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::dropdown_menu::DropdownMenuSubTrigger {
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
                class: DROPDOWN_MENU_SUB_TRIGGER_ICON_CLASS,
            }
        }
    }
}

/// Properties for [`DropdownMenuSubContent`].
#[derive(Clone, PartialEq, Props)]
pub struct DropdownMenuSubContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub side: Option<DropdownMenuSide>,
    #[props(default)]
    pub align: Option<DropdownMenuAlign>,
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
    pub child: Option<Callback<FloatingContentChildProps, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Floating submenu content panel anchored to [`DropdownMenuSubTrigger`].
#[component]
pub fn DropdownMenuSubContent(props: DropdownMenuSubContentProps) -> Element {
    let merged_class =
        crate::utils::cn2(DROPDOWN_MENU_SUB_CONTENT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "dropdown-menu-sub-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::dropdown_menu::DropdownMenuSubContent {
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

pub use self::{
    DropdownMenu as Root,
    DropdownMenuProps as RootProps,
    DropdownMenuPortal as Portal,
    DropdownMenuPortalProps as PortalProps,
    DropdownMenuTrigger as Trigger,
    DropdownMenuTriggerProps as TriggerProps,
    DropdownMenuContent as Content,
    DropdownMenuContentProps as ContentProps,
    DropdownMenuGroup as Group,
    DropdownMenuGroupProps as GroupProps,
    DropdownMenuItem as Item,
    DropdownMenuItemProps as ItemProps,
    DropdownMenuCheckboxItem as CheckboxItem,
    DropdownMenuCheckboxItemProps as CheckboxItemProps,
    DropdownMenuRadioGroup as RadioGroup,
    DropdownMenuRadioGroupProps as RadioGroupProps,
    DropdownMenuRadioItem as RadioItem,
    DropdownMenuRadioItemProps as RadioItemProps,
    DropdownMenuLabel as Label,
    DropdownMenuLabelProps as LabelProps,
    DropdownMenuSeparator as Separator,
    DropdownMenuSeparatorProps as SeparatorProps,
    DropdownMenuShortcut as Shortcut,
    DropdownMenuShortcutProps as ShortcutProps,
    DropdownMenuSub as Sub,
    DropdownMenuSubProps as SubProps,
    DropdownMenuSubTrigger as SubTrigger,
    DropdownMenuSubTriggerProps as SubTriggerProps,
    DropdownMenuSubContent as SubContent,
    DropdownMenuSubContentProps as SubContentProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdown_menu_markers_and_variants_match_contract() {
        assert_eq!(DropdownMenuItemVariant::Default.as_str(), "default");
        assert_eq!(DropdownMenuItemVariant::Destructive.as_str(), "destructive");

        let content_tokens: Vec<&str> = DROPDOWN_MENU_CONTENT_BASE_CLASS
            .split_whitespace()
            .collect();
        assert!(content_tokens.contains(&"cn-menu-target"));
        assert!(content_tokens.contains(&"cn-menu-translucent"));
        assert!(content_tokens.contains(&"min-w-(--radix-dropdown-menu-trigger-width)"));
        assert!(!content_tokens.contains(&"w-(--radix-dropdown-menu-trigger-width)"));

        let sub_content_tokens: Vec<&str> = DROPDOWN_MENU_SUB_CONTENT_BASE_CLASS
            .split_whitespace()
            .collect();
        assert!(sub_content_tokens.contains(&"cn-menu-target"));
        assert!(sub_content_tokens.contains(&"cn-menu-translucent"));

        let icon_tokens: Vec<&str> = DROPDOWN_MENU_SUB_TRIGGER_ICON_CLASS
            .split_whitespace()
            .collect();
        assert!(icon_tokens.contains(&"cn-rtl-flip"));
        assert!(icon_tokens.contains(&"ms-auto"));
    }

    #[test]
    fn dropdown_menu_omits_data_inset_when_false_and_emits_true_when_enabled() {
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
                    DropdownMenu {
                        default_open: true,
                        DropdownMenuTrigger { "Open" }
                        DropdownMenuContent {
                            portal_disabled: true,
                            DropdownMenuLabel { "Account" }
                            DropdownMenuGroup {
                                DropdownMenuItem {
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        let mut out = plain_out.borrow_mut();
                                        for attr in &attrs {
                                            if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                                out.push((attr.name.to_string(), val.clone()));
                                            }
                                        }
                                        rsx! { div { ..attrs } }
                                    }),
                                    "Profile"
                                    DropdownMenuShortcut { "⇧⌘P" }
                                }
                                DropdownMenuItem {
                                    inset: true,
                                    variant: DropdownMenuItemVariant::Destructive,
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
                            DropdownMenuSeparator {}
                            DropdownMenuCheckboxItem {
                                default_checked: CheckedState::Checked,
                                "Show status bar"
                            }
                            DropdownMenuRadioGroup {
                                default_value: "top",
                                DropdownMenuRadioItem { value: "top", "Top" }
                            }
                            DropdownMenuSub {
                                DropdownMenuSubTrigger { "More" }
                                DropdownMenuSubContent {
                                    DropdownMenuItem { "Sub item" }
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
                .any(|(k, v)| k == "data-slot" && v == "dropdown-menu-item"),
            "expected data-slot=dropdown-menu-item, got: {plain:?}"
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
