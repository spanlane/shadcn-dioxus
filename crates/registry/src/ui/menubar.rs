//! Menubar components wrapping `monoxus::menubar`.

use dioxus::prelude::*;
use monoxus::foundation::compose::{FloatingContentChildProps, merge_props};
use monoxus::foundation::overlay::{
    DismissBehavior, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
use monoxus::foundation::shared::Direction;
use monoxus::kernel::ChangeEvent;
use monoxus::menu::{CheckedState, MenuOutsideEvent, MenuPreventableEvent, MenuSelectEvent};

const MENUBAR_BASE_CLASS: &str = "cn-menubar flex items-center";
const MENUBAR_TRIGGER_BASE_CLASS: &str =
    "cn-menubar-trigger flex items-center outline-hidden select-none";
const MENUBAR_CONTENT_BASE_CLASS: &str = "cn-menubar-content cn-menu-target cn-menu-translucent z-50 origin-(--radix-menubar-content-transform-origin) overflow-hidden";
const MENUBAR_ITEM_BASE_CLASS: &str = "cn-menubar-item group/menubar-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none [&_svg]:pointer-events-none [&_svg]:shrink-0";
const MENUBAR_CHECKBOX_ITEM_BASE_CLASS: &str = "cn-menubar-checkbox-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none [&_svg]:pointer-events-none [&_svg]:shrink-0";
const MENUBAR_CHECKBOX_INDICATOR_CLASS: &str = "cn-menubar-checkbox-item-indicator pointer-events-none absolute flex items-center justify-center";
const MENUBAR_RADIO_ITEM_BASE_CLASS: &str = "cn-menubar-radio-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none [&_svg]:pointer-events-none [&_svg]:shrink-0";
const MENUBAR_RADIO_INDICATOR_CLASS: &str =
    "cn-menubar-radio-item-indicator pointer-events-none absolute flex items-center justify-center";
const MENUBAR_LABEL_BASE_CLASS: &str = "cn-menubar-label";
const MENUBAR_SEPARATOR_BASE_CLASS: &str = "cn-menubar-separator -mx-1 my-1 h-px";
const MENUBAR_SHORTCUT_BASE_CLASS: &str = "cn-menubar-shortcut ms-auto";
const MENUBAR_SUB_TRIGGER_BASE_CLASS: &str =
    "cn-menubar-sub-trigger flex cursor-default items-center outline-none select-none";
const MENUBAR_SUB_TRIGGER_ICON_CLASS: &str = "cn-rtl-flip ms-auto size-4";
const MENUBAR_SUB_CONTENT_BASE_CLASS: &str = "cn-menubar-sub-content cn-menu-target cn-menu-translucent z-50 origin-(--radix-menubar-content-transform-origin) overflow-hidden";

/// Component-prefixed side placement alias for [`MenubarContent`] and [`MenubarSubContent`].
pub type MenubarSide = PlacementSide;
/// Component-prefixed alignment alias for [`MenubarContent`] and [`MenubarSubContent`].
pub type MenubarAlign = PlacementAlign;

pub use shadcn_core::variants::MenubarItemVariant;

/// Properties for [`Menubar`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarProps {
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
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default)]
    pub submenu_open_delay_ms: Option<u64>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Horizontal desktop-style menu bar wrapping `monoxus::menubar::MenubarRoot`.
#[component]
pub fn Menubar(props: MenubarProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "menubar", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::menubar::MenubarRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            on_value_change_details: props.on_value_change_details,
            dir: props.dir,
            loop_focus: props.loop_focus,
            submenu_open_delay_ms: props.submenu_open_delay_ms,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`MenubarMenu`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarMenuProps {
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub children: Element,
}

/// Top-level menu slot inside [`Menubar`] wrapping `monoxus::menubar::MenubarMenu`.
#[component]
pub fn MenubarMenu(props: MenubarMenuProps) -> Element {
    rsx! {
        monoxus::menubar::MenubarMenu {
            value: props.value,
            on_open_change_details: props.on_open_change_details,
            on_open_change_complete: props.on_open_change_complete,
            {props.children}
        }
    }
}

/// Properties for [`MenubarGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarGroupProps {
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

/// Semantic item group inside a [`MenubarContent`] wrapping `monoxus::menubar::MenubarGroup`.
#[component]
pub fn MenubarGroup(props: MenubarGroupProps) -> Element {
    let merged_class = props
        .class
        .as_deref()
        .map(|cls| crate::utils::cn2("", Some(cls)));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "menubar-group", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::menubar::MenubarGroup {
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

/// Properties for [`MenubarPortal`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub children: Element,
}

/// Portal container for floating menubar surfaces wrapping `monoxus::menubar::MenubarPortal`.
#[component]
pub fn MenubarPortal(props: MenubarPortalProps) -> Element {
    rsx! {
        monoxus::menubar::MenubarPortal {
            host: props.host,
            disabled: props.disabled,
            force_mount: props.force_mount,
            {props.children}
        }
    }
}

/// Properties for [`MenubarRadioGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarRadioGroupProps {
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
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Exclusive single-selection radio group inside [`MenubarContent`].
#[component]
pub fn MenubarRadioGroup(props: MenubarRadioGroupProps) -> Element {
    let merged_class = props
        .class
        .as_deref()
        .map(|cls| crate::utils::cn2("", Some(cls)));
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "menubar-radio-group",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::menubar::MenubarRadioGroup {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            on_value_change_details: props.on_value_change_details,
            aria_labelledby: props.aria_labelledby,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`MenubarTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarTriggerProps {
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

/// Interactive trigger button inside [`MenubarMenu`] wrapping `monoxus::menubar::MenubarTrigger`.
#[component]
pub fn MenubarTrigger(props: MenubarTriggerProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_TRIGGER_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "menubar-trigger", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::menubar::MenubarTrigger {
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

/// Properties for [`MenubarContent`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub side: Option<MenubarSide>,
    #[props(default = MenubarAlign::Start)]
    pub align: MenubarAlign,
    #[props(default = 8.0)]
    pub side_offset: f32,
    #[props(default = -4.0)]
    pub align_offset: f32,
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
    pub portal_host: Option<PortalHost>,
    #[props(default = false)]
    pub portal_disabled: bool,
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
    pub child: Option<Callback<FloatingContentChildProps, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Floating menu panel rendered inside [`MenubarPortal`], defaulting to `align = Start`,
/// `align_offset = -4.0`, and `side_offset = 8.0`.
#[component]
pub fn MenubarContent(props: MenubarContentProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_CONTENT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "menubar-content", None, false)],
        props.attributes,
    );

    rsx! {
        MenubarPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::menubar::MenubarContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                custom_anchor: props.custom_anchor,
                side: props.side,
                align: Some(props.align),
                side_offset: Some(props.side_offset),
                align_offset: Some(props.align_offset),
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

/// Properties for [`MenubarItem`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub inset: bool,
    #[props(default)]
    pub variant: MenubarItemVariant,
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

/// Actionable item inside [`MenubarContent`] wrapping `monoxus::menubar::MenubarItem`.
#[component]
pub fn MenubarItem(props: MenubarItemProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_ITEM_BASE_CLASS, props.class.as_deref());
    let mut base = vec![
        Attribute::new("data-slot", "menubar-item", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
    ];
    if props.inset {
        base.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::menubar::MenubarItem {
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

/// Properties for [`MenubarCheckboxItem`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarCheckboxItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub inset: bool,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default)]
    pub checked: Option<CheckedState>,
    #[props(default)]
    pub default_checked: CheckedState,
    #[props(default)]
    pub on_checked_change: Option<EventHandler<CheckedState>>,
    #[props(default)]
    pub on_checked_change_details: Option<EventHandler<ChangeEvent<CheckedState>>>,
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

/// Checkable menu item inside [`MenubarContent`] with a leading check indicator.
#[component]
pub fn MenubarCheckboxItem(props: MenubarCheckboxItemProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_CHECKBOX_ITEM_BASE_CLASS, props.class.as_deref());
    let indicator_class = crate::utils::cn2(MENUBAR_CHECKBOX_INDICATOR_CLASS, None);
    let mut base = vec![Attribute::new(
        "data-slot",
        "menubar-checkbox-item",
        None,
        false,
    )];
    if props.inset {
        base.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::menubar::MenubarCheckboxItem {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            checked: props.checked,
            default_checked: props.default_checked,
            on_checked_change: props.on_checked_change,
            on_checked_change_details: props.on_checked_change_details,
            disabled: props.disabled,
            text_value: props.text_value,
            close_on_select: props.close_on_select,
            on_select: props.on_select,
            child: props.child,
            attributes: attributes,
            span {
                class: indicator_class,
                monoxus::menubar::MenubarItemIndicator {
                    crate::icons::Check {}
                }
            }
            {props.children}
        }
    }
}

/// Properties for [`MenubarRadioItem`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarRadioItemProps {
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

/// Exclusive radio menu item inside [`MenubarRadioGroup`] with a leading check indicator.
#[component]
pub fn MenubarRadioItem(props: MenubarRadioItemProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_RADIO_ITEM_BASE_CLASS, props.class.as_deref());
    let indicator_class = crate::utils::cn2(MENUBAR_RADIO_INDICATOR_CLASS, None);
    let mut base = vec![Attribute::new(
        "data-slot",
        "menubar-radio-item",
        None,
        false,
    )];
    if props.inset {
        base.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::menubar::MenubarRadioItem {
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
                class: indicator_class,
                monoxus::menubar::MenubarItemIndicator {
                    crate::icons::Check {}
                }
            }
            {props.children}
        }
    }
}

/// Properties for [`MenubarLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarLabelProps {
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

/// Non-interactive section label inside [`MenubarContent`].
#[component]
pub fn MenubarLabel(props: MenubarLabelProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_LABEL_BASE_CLASS, props.class.as_deref());
    let mut base = vec![Attribute::new("data-slot", "menubar-label", None, false)];
    if props.inset {
        base.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::menubar::MenubarLabel {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`MenubarSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarSeparatorProps {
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

/// Visual horizontal divider inside [`MenubarContent`].
#[component]
pub fn MenubarSeparator(props: MenubarSeparatorProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_SEPARATOR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "menubar-separator",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::menubar::MenubarSeparator {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`MenubarShortcut`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarShortcutProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Right-aligned keyboard shortcut hint displayed inside a [`MenubarItem`].
#[component]
pub fn MenubarShortcut(props: MenubarShortcutProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_SHORTCUT_BASE_CLASS, props.class.as_deref());

    rsx! {
        span {
            "data-slot": "menubar-shortcut",
            class: merged_class,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`MenubarSub`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarSubProps {
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub open_delay_ms: Option<u64>,
    #[props(default)]
    pub children: Element,
}

/// Nested submenu state container inside [`MenubarContent`].
#[component]
pub fn MenubarSub(props: MenubarSubProps) -> Element {
    rsx! {
        monoxus::menubar::MenubarSub {
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_details: props.on_open_change_details,
            open_delay_ms: props.open_delay_ms,
            {props.children}
        }
    }
}

/// Properties for [`MenubarSubTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarSubTriggerProps {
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

/// Trigger item that opens a nested [`MenubarSub`] with a trailing chevron icon.
#[component]
pub fn MenubarSubTrigger(props: MenubarSubTriggerProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_SUB_TRIGGER_BASE_CLASS, props.class.as_deref());
    let mut base = vec![Attribute::new(
        "data-slot",
        "menubar-sub-trigger",
        None,
        false,
    )];
    if props.inset {
        base.push(Attribute::new("data-inset", "true", None, false));
    }
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::menubar::MenubarSubTrigger {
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
                class: MENUBAR_SUB_TRIGGER_ICON_CLASS,
            }
        }
    }
}

/// Properties for [`MenubarSubContent`].
#[derive(Clone, PartialEq, Props)]
pub struct MenubarSubContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub side: Option<MenubarSide>,
    #[props(default)]
    pub align: Option<MenubarAlign>,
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

/// Floating nested submenu surface wrapping `monoxus::menubar::MenubarSubContent`.
#[component]
pub fn MenubarSubContent(props: MenubarSubContentProps) -> Element {
    let merged_class = crate::utils::cn2(MENUBAR_SUB_CONTENT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "menubar-sub-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        MenubarPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::menubar::MenubarSubContent {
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

pub use self::{
    Menubar as Root,
    MenubarProps as RootProps,
    MenubarMenu as Menu,
    MenubarMenuProps as MenuProps,
    MenubarGroup as Group,
    MenubarGroupProps as GroupProps,
    MenubarPortal as Portal,
    MenubarPortalProps as PortalProps,
    MenubarRadioGroup as RadioGroup,
    MenubarRadioGroupProps as RadioGroupProps,
    MenubarTrigger as Trigger,
    MenubarTriggerProps as TriggerProps,
    MenubarContent as Content,
    MenubarContentProps as ContentProps,
    MenubarItem as Item,
    MenubarItemProps as ItemProps,
    MenubarCheckboxItem as CheckboxItem,
    MenubarCheckboxItemProps as CheckboxItemProps,
    MenubarRadioItem as RadioItem,
    MenubarRadioItemProps as RadioItemProps,
    MenubarLabel as Label,
    MenubarLabelProps as LabelProps,
    MenubarSeparator as Separator,
    MenubarSeparatorProps as SeparatorProps,
    MenubarShortcut as Shortcut,
    MenubarShortcutProps as ShortcutProps,
    MenubarSub as Sub,
    MenubarSubProps as SubProps,
    MenubarSubTrigger as SubTrigger,
    MenubarSubTriggerProps as SubTriggerProps,
    MenubarSubContent as SubContent,
    MenubarSubContentProps as SubContentProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menubar_item_variant_and_base_tokens_are_consistent() {
        assert_eq!(MenubarItemVariant::default(), MenubarItemVariant::Default);
        assert_eq!(MenubarItemVariant::Default.as_str(), "default");
        assert_eq!(MenubarItemVariant::Destructive.as_str(), "destructive");

        let content_classes = crate::utils::cn2(MENUBAR_CONTENT_BASE_CLASS, None);
        let content_tokens: Vec<&str> = content_classes.split_whitespace().collect();
        assert!(content_tokens.contains(&"cn-menu-target"));
        assert!(content_tokens.contains(&"cn-menu-translucent"));
        assert!(content_tokens.contains(&"z-50"));

        let sub_icon_tokens: Vec<&str> =
            MENUBAR_SUB_TRIGGER_ICON_CLASS.split_whitespace().collect();
        assert!(sub_icon_tokens.contains(&"cn-rtl-flip"));
        assert!(sub_icon_tokens.contains(&"ms-auto"));
    }

    #[test]
    fn menubar_mounts_and_omits_data_inset_when_false() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured_normal: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_inset: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));

        type AttrLog = Rc<RefCell<Vec<(String, String)>>>;
        let mut dom = VirtualDom::new_with_props(
            |(normal_cap, inset_cap): (AttrLog, AttrLog)| {
                rsx! {
                    Menubar {
                        default_value: "file",
                        MenubarMenu {
                            value: "file",
                            MenubarTrigger { "File" }
                            MenubarContent {
                                force_mount: true,
                                MenubarLabel { "Actions" }
                                MenubarItem {
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        let mut out = normal_cap.borrow_mut();
                                        for attr in &attrs {
                                            if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                                out.push((attr.name.to_string(), val.clone()));
                                            }
                                        }
                                        rsx! { div { ..attrs, "New Tab" } }
                                    }),
                                    "New Tab"
                                }
                                MenubarItem {
                                    inset: true,
                                    variant: MenubarItemVariant::Destructive,
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        let mut out = inset_cap.borrow_mut();
                                        for attr in &attrs {
                                            if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                                out.push((attr.name.to_string(), val.clone()));
                                            }
                                        }
                                        rsx! { div { ..attrs, "Delete" } }
                                    }),
                                    "Delete"
                                }
                                MenubarSeparator {}
                                MenubarCheckboxItem { "Status Bar" }
                                MenubarRadioGroup {
                                    default_value: "andy",
                                    MenubarRadioItem { value: "andy", "Andy" }
                                }
                                MenubarSub {
                                    MenubarSubTrigger { "Share" }
                                    MenubarSubContent {
                                        MenubarItem { "Email link" }
                                    }
                                }
                                MenubarShortcut { "⌘T" }
                            }
                        }
                    }
                }
            },
            (captured_normal.clone(), captured_inset.clone()),
        );
        dom.rebuild_in_place();

        let normal_attrs = captured_normal.borrow();
        assert!(
            normal_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "menubar-item"),
            "expected data-slot=menubar-item, got: {normal_attrs:?}"
        );
        assert!(
            normal_attrs
                .iter()
                .any(|(k, v)| k == "data-variant" && v == "default"),
            "expected data-variant=default, got: {normal_attrs:?}"
        );
        assert!(
            !normal_attrs.iter().any(|(k, _)| k == "data-inset"),
            "expected data-inset to be omitted when inset == false, got: {normal_attrs:?}"
        );

        let inset_attrs = captured_inset.borrow();
        assert!(
            inset_attrs
                .iter()
                .any(|(k, v)| k == "data-inset" && v == "true"),
            "expected data-inset=true when inset == true, got: {inset_attrs:?}"
        );
        assert!(
            inset_attrs
                .iter()
                .any(|(k, v)| k == "data-variant" && v == "destructive"),
            "expected data-variant=destructive, got: {inset_attrs:?}"
        );
    }
}
