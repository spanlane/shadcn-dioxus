//! Select dropdown components wrapping `monoxus::select`.

use dioxus::prelude::*;
use monoxus::foundation::compose::{FloatingContentChildProps, merge_props};
use monoxus::foundation::overlay::{
    DismissBehavior, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
use monoxus::foundation::shared::{
    CloseAutoFocusEvent, Direction, EscapeKeyDownEvent, PointerDownOutsideEvent,
};
pub use monoxus::select::{SelectItemData, SelectMode, SelectPosition};

/// Placement side for [`SelectContent`].
pub type SelectSide = PlacementSide;

/// Placement alignment for [`SelectContent`].
pub type SelectAlign = PlacementAlign;

pub use shadcn_core::variants::SelectTriggerSize;

const SELECT_GROUP_BASE_CLASS: &str = "cn-select-group";
const SELECT_VALUE_BASE_CLASS: &str = "cn-select-value data-placeholder:text-muted-foreground";
const SELECT_TRIGGER_BASE_CLASS: &str = "cn-select-trigger flex w-fit items-center justify-between whitespace-nowrap outline-none disabled:cursor-not-allowed disabled:opacity-50 data-placeholder:text-muted-foreground *:data-[slot=select-value]:line-clamp-1 *:data-[slot=select-value]:flex *:data-[slot=select-value]:items-center [&_svg]:pointer-events-none [&_svg]:shrink-0";
const SELECT_TRIGGER_ICON_CLASS: &str = "cn-select-trigger-icon pointer-events-none";
const SELECT_CONTENT_BASE_CLASS: &str = "cn-select-content cn-menu-target cn-menu-translucent relative z-50 max-h-(--radix-select-content-available-height) origin-(--radix-select-content-transform-origin) overflow-hidden outline-none data-[align-trigger=true]:animate-none";
const SELECT_VIEWPORT_BASE_CLASS: &str = "cn-select-viewport no-scrollbar scroll-my-1 data-[position=popper]:min-h-(--radix-select-trigger-height) data-[position=popper]:w-full data-[position=popper]:min-w-(--radix-select-trigger-width)";
const SELECT_LABEL_BASE_CLASS: &str = "cn-select-label";
const SELECT_ITEM_BASE_CLASS: &str = "cn-select-item relative flex w-full cursor-default items-center outline-hidden select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground not-data-[variant=destructive]:data-highlighted:**:text-accent-foreground data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const SELECT_ITEM_INDICATOR_CLASS: &str = "cn-select-item-indicator";
const SELECT_ITEM_INDICATOR_ICON_CLASS: &str = "cn-select-item-indicator-icon pointer-events-none";
const SELECT_SEPARATOR_BASE_CLASS: &str = "cn-select-separator pointer-events-none";
const SELECT_SCROLL_UP_BUTTON_BASE_CLASS: &str = "cn-select-scroll-up-button";
const SELECT_SCROLL_DOWN_BUTTON_BASE_CLASS: &str = "cn-select-scroll-down-button";

/// Properties for [`Select`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub mode: SelectMode,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub values: Option<Vec<String>>,
    #[props(default)]
    pub default_values: Option<Vec<String>>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_value_change: Option<EventHandler<Option<String>>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<String>>>,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default = false)]
    pub allow_deselect: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default, into)]
    pub autocomplete: Option<String>,
    #[props(default)]
    pub items: Option<Vec<SelectItemData>>,
    #[props(default = false)]
    pub loop_selection: bool,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub children: Element,
}

/// Root provider coordinating select state, keyboard navigation, and form integration.
#[component]
pub fn Select(props: SelectProps) -> Element {
    rsx! {
        monoxus::select::SelectRoot {
            id: props.id,
            mode: props.mode,
            value: props.value,
            default_value: props.default_value,
            values: props.values,
            default_values: props.default_values,
            open: props.open,
            default_open: props.default_open,
            on_value_change: props.on_value_change,
            on_values_change: props.on_values_change,
            on_open_change: props.on_open_change,
            on_open_change_complete: props.on_open_change_complete,
            on_focus_out: props.on_focus_out,
            allow_deselect: props.allow_deselect,
            disabled: props.disabled,
            required: props.required,
            invalid: props.invalid,
            name: props.name,
            form: props.form,
            autocomplete: props.autocomplete,
            items: props.items,
            loop_selection: props.loop_selection,
            dir: props.dir,
            {props.children}
        }
    }
}

/// Properties for [`SelectGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Semantic group container for related [`SelectItem`] options.
#[component]
pub fn SelectGroup(props: SelectGroupProps) -> Element {
    let merged_class = crate::utils::cn2(SELECT_GROUP_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "select-group", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::select::SelectGroup {
            id: props.id,
            aria_labelledby: props.aria_labelledby,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`SelectValue`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectValueProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Displays the selected item's label or placeholder text inside [`SelectTrigger`].
#[component]
pub fn SelectValue(props: SelectValueProps) -> Element {
    let merged_class = crate::utils::cn2(SELECT_VALUE_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "select-value", None, false)],
        props.attributes,
    );

    if let Some(children) = props.children {
        return rsx! {
            monoxus::select::SelectValue {
                id: props.id,
                placeholder: props.placeholder,
                class: merged_class,
                style: props.style,
                child: props.child,
                attributes: attributes,
                {children}
            }
        };
    }

    rsx! {
        monoxus::select::SelectValue {
            id: props.id,
            placeholder: props.placeholder,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`SelectTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub size: SelectTriggerSize,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Button trigger opening [`SelectContent`] with a trailing chevron icon.
#[component]
pub fn SelectTrigger(props: SelectTriggerProps) -> Element {
    let merged_class = crate::utils::cn2(SELECT_TRIGGER_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "select-trigger", None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::select::SelectTrigger {
            id: props.id,
            disabled: props.disabled,
            invalid: props.invalid,
            aria_describedby: props.aria_describedby,
            aria_labelledby: props.aria_labelledby,
            on_blur: props.on_blur,
            on_focus: props.on_focus,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
            monoxus::select::SelectIcon {
                crate::icons::ChevronDown {
                    class: SELECT_TRIGGER_ICON_CLASS,
                }
            }
        }
    }
}

/// Properties for [`SelectContent`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = SelectPosition::ItemAligned)]
    pub position: SelectPosition,
    #[props(default = PlacementSide::Bottom)]
    pub side: SelectSide,
    #[props(default = 4.0)]
    pub side_offset: f32,
    #[props(default = PlacementAlign::Center)]
    pub align: SelectAlign,
    #[props(default = 0.0)]
    pub align_offset: f32,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default = 0.0)]
    pub collision_padding: f32,
    #[props(default = 0.0)]
    pub arrow_padding: f32,
    #[props(default)]
    pub sticky: Option<StickyStrategy>,
    #[props(default = false)]
    pub hide_when_detached: bool,
    #[props(default = false)]
    pub same_width: bool,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default = false)]
    pub prevent_scroll: bool,
    #[props(default = false)]
    pub prevent_overflow_text_selection: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub escape_key_down_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub interact_outside_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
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

/// Portaled floating listbox surface wrapping `SelectViewport` and scroll buttons.
#[component]
pub fn SelectContent(props: SelectContentProps) -> Element {
    let merged_class = crate::utils::cn2(SELECT_CONTENT_BASE_CLASS, props.class.as_deref());
    let viewport_class = crate::utils::cn2(SELECT_VIEWPORT_BASE_CLASS, None);
    let align_trigger = if props.position == SelectPosition::ItemAligned {
        "true"
    } else {
        "false"
    };
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "select-content", None, false),
            Attribute::new("data-align-trigger", align_trigger, None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::select::SelectPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::select::SelectContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                position: props.position,
                side: props.side,
                side_offset: props.side_offset,
                align: props.align,
                align_offset: props.align_offset,
                avoid_collisions: props.avoid_collisions,
                collision_boundary: props.collision_boundary,
                collision_padding: props.collision_padding,
                arrow_padding: props.arrow_padding,
                sticky: props.sticky,
                hide_when_detached: props.hide_when_detached,
                same_width: props.same_width,
                custom_anchor: props.custom_anchor,
                prevent_scroll: props.prevent_scroll,
                prevent_overflow_text_selection: props.prevent_overflow_text_selection,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                escape_key_down_behavior: props.escape_key_down_behavior,
                interact_outside_behavior: props.interact_outside_behavior,
                on_pointer_down_outside: props.on_pointer_down_outside,
                on_escape_key_down: props.on_escape_key_down,
                on_close_auto_focus: props.on_close_auto_focus,
                child: props.child,
                attributes: attributes,
                SelectScrollUpButton {}
                monoxus::select::SelectViewport {
                    class: viewport_class,
                    attributes: vec![Attribute::new(
                        "data-position",
                        props.position.as_str(),
                        None,
                        false,
                    )],
                    {props.children}
                }
                SelectScrollDownButton {}
            }
        }
    }
}

/// Properties for [`SelectLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectLabelProps {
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
    #[props(default)]
    pub children: Element,
}

/// Non-interactive heading labeling a [`SelectGroup`].
#[component]
pub fn SelectLabel(props: SelectLabelProps) -> Element {
    let merged_class = crate::utils::cn2(SELECT_LABEL_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "select-label", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::select::SelectLabel {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`SelectItem`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(into)]
    pub value: String,
    #[props(default, into)]
    pub text: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_highlight: Option<EventHandler<()>>,
    #[props(default)]
    pub on_unhighlight: Option<EventHandler<()>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Selectable option inside [`SelectContent`] with check indicator and highlight styling.
#[component]
pub fn SelectItem(props: SelectItemProps) -> Element {
    let merged_class = crate::utils::cn2(SELECT_ITEM_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "select-item", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::select::SelectItem {
            id: props.id,
            value: props.value,
            text: props.text,
            disabled: props.disabled,
            class: merged_class,
            style: props.style,
            on_highlight: props.on_highlight,
            on_unhighlight: props.on_unhighlight,
            child: props.child,
            attributes: attributes,
            span {
                class: SELECT_ITEM_INDICATOR_CLASS,
                monoxus::select::SelectItemIndicator {
                    crate::icons::Check {
                        class: SELECT_ITEM_INDICATOR_ICON_CLASS,
                    }
                }
            }
            monoxus::select::SelectItemText {
                {props.children}
            }
        }
    }
}

/// Properties for [`SelectSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectSeparatorProps {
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

/// Visual divider between option groups in [`SelectContent`].
#[component]
pub fn SelectSeparator(props: SelectSeparatorProps) -> Element {
    let merged_class = crate::utils::cn2(SELECT_SEPARATOR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "select-separator", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::select::SelectSeparator {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`SelectScrollUpButton`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectScrollUpButtonProps {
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
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Upward scroll affordance rendered at the top of [`SelectContent`].
#[component]
pub fn SelectScrollUpButton(props: SelectScrollUpButtonProps) -> Element {
    let merged_class =
        crate::utils::cn2(SELECT_SCROLL_UP_BUTTON_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "select-scroll-up-button",
            None,
            false,
        )],
        props.attributes,
    );
    let content = props
        .children
        .unwrap_or_else(|| rsx! { crate::icons::ChevronUp {} });

    rsx! {
        monoxus::select::SelectScrollUpButton {
            id: props.id,
            class: merged_class,
            style: props.style,
            force_mount: props.force_mount,
            child: props.child,
            attributes: attributes,
            {content}
        }
    }
}

/// Properties for [`SelectScrollDownButton`].
#[derive(Clone, PartialEq, Props)]
pub struct SelectScrollDownButtonProps {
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
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Downward scroll affordance rendered at the bottom of [`SelectContent`].
#[component]
pub fn SelectScrollDownButton(props: SelectScrollDownButtonProps) -> Element {
    let merged_class =
        crate::utils::cn2(SELECT_SCROLL_DOWN_BUTTON_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "select-scroll-down-button",
            None,
            false,
        )],
        props.attributes,
    );
    let content = props
        .children
        .unwrap_or_else(|| rsx! { crate::icons::ChevronDown {} });

    rsx! {
        monoxus::select::SelectScrollDownButton {
            id: props.id,
            class: merged_class,
            style: props.style,
            force_mount: props.force_mount,
            child: props.child,
            attributes: attributes,
            {content}
        }
    }
}

pub use self::{
    Select as Root,
    SelectProps as RootProps,
    SelectGroup as Group,
    SelectGroupProps as GroupProps,
    SelectValue as Value,
    SelectValueProps as ValueProps,
    SelectTrigger as Trigger,
    SelectTriggerProps as TriggerProps,
    SelectContent as Content,
    SelectContentProps as ContentProps,
    SelectLabel as Label,
    SelectLabelProps as LabelProps,
    SelectItem as Item,
    SelectItemProps as ItemProps,
    SelectSeparator as Separator,
    SelectSeparatorProps as SeparatorProps,
    SelectScrollUpButton as ScrollUpButton,
    SelectScrollUpButtonProps as ScrollUpButtonProps,
    SelectScrollDownButton as ScrollDownButton,
    SelectScrollDownButtonProps as ScrollDownButtonProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_enums_emit_expected_data_values() {
        assert_eq!(SelectTriggerSize::Default.as_str(), "default");
        assert_eq!(SelectTriggerSize::Sm.as_str(), "sm");
        assert_eq!(SelectPosition::default(), SelectPosition::ItemAligned);
        assert_eq!(SelectPosition::ItemAligned.as_str(), "item-aligned");
        assert_eq!(SelectPosition::Popper.as_str(), "popper");
    }

    #[test]
    fn select_content_defaults_to_item_aligned_position() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Select {
                    default_open: true,
                    SelectTrigger { SelectValue { placeholder: "Pick" } }
                    SelectContent {
                        portal_disabled: true,
                        SelectItem { value: "a", "A" }
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let has_align_true = mutations.edits.iter().any(|edit| {
            matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-align-trigger" && val == "true"
            )
        });
        let has_item_aligned = mutations.edits.iter().any(|edit| {
            matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-position" && val == "item-aligned"
            )
        });
        assert!(
            has_align_true,
            "default SelectContent must emit data-align-trigger=true"
        );
        assert!(
            has_item_aligned,
            "default SelectContent must emit data-position=item-aligned"
        );
    }

    #[test]
    fn select_classes_preserve_highlighted_placeholder_and_menu_markers() {
        let item_tokens: Vec<&str> = SELECT_ITEM_BASE_CLASS.split_whitespace().collect();
        assert!(item_tokens.contains(&"data-highlighted:bg-accent"));
        assert!(item_tokens.contains(&"data-highlighted:text-accent-foreground"));
        assert!(
            item_tokens
                .contains(&"not-data-[variant=destructive]:data-highlighted:**:text-accent-foreground")
        );

        let trigger_tokens: Vec<&str> = SELECT_TRIGGER_BASE_CLASS.split_whitespace().collect();
        assert!(trigger_tokens.contains(&"data-placeholder:text-muted-foreground"));
        assert!(
            !trigger_tokens
                .iter()
                .any(|t| t.starts_with("data-[placeholder]:"))
        );

        let value_tokens: Vec<&str> = SELECT_VALUE_BASE_CLASS.split_whitespace().collect();
        assert!(value_tokens.contains(&"data-placeholder:text-muted-foreground"));
        assert!(
            !value_tokens
                .iter()
                .any(|t| t.starts_with("data-[placeholder]:"))
        );

        let content_tokens: Vec<&str> = SELECT_CONTENT_BASE_CLASS.split_whitespace().collect();
        assert!(content_tokens.contains(&"cn-menu-target"));
        assert!(content_tokens.contains(&"cn-menu-translucent"));
        assert!(content_tokens.contains(&"overflow-hidden"));
        assert!(content_tokens.contains(&"outline-none"));
        assert!(!content_tokens.contains(&"overflow-y-auto"));
        assert!(!content_tokens.iter().any(|t| t.contains("translate-")));

        let viewport_tokens: Vec<&str> = SELECT_VIEWPORT_BASE_CLASS.split_whitespace().collect();
        assert!(viewport_tokens.contains(&"no-scrollbar"));
        assert!(viewport_tokens.contains(&"scroll-my-1"));
        assert!(
            viewport_tokens.contains(&"data-[position=popper]:min-h-(--radix-select-trigger-height)")
        );
        assert!(
            viewport_tokens.contains(&"data-[position=popper]:min-w-(--radix-select-trigger-width)")
        );
    }

    #[test]
    fn select_mounts_and_emits_data_slots_and_floating_child_props() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let trigger_attrs: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let content_attrs: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let trigger_capture = trigger_attrs.clone();
        let content_capture = content_attrs.clone();

        type AttrLog = Rc<RefCell<Vec<(String, String)>>>;
        let mut dom = VirtualDom::new_with_props(
            |(trigger_out, content_out): (AttrLog, AttrLog)| {
                rsx! {
                    Select {
                        default_open: true,
                        default_value: "apple",
                        SelectTrigger {
                            size: SelectTriggerSize::Sm,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let mut out = trigger_out.borrow_mut();
                                for attr in &attrs {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! { button { ..attrs } }
                            }),
                            SelectValue { placeholder: "Pick a fruit" }
                        }
                        SelectContent {
                            portal_disabled: true,
                            position: SelectPosition::Popper,
                            child: Callback::new(move |floating: FloatingContentChildProps| {
                                let mut out = content_out.borrow_mut();
                                for attr in &floating.props {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! {
                                    div {
                                        ..floating.wrapper_props,
                                        div {
                                            ..floating.props,
                                        }
                                    }
                                }
                            }),
                            SelectGroup {
                                SelectLabel { "Fruits" }
                                SelectItem { value: "apple", "Apple" }
                                SelectSeparator {}
                                SelectItem { value: "banana", "Banana" }
                            }
                        }
                    }
                }
            },
            (trigger_capture, content_capture),
        );
        dom.rebuild_in_place();

        let t_attrs = trigger_attrs.borrow();
        assert!(
            t_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "select-trigger"),
            "expected data-slot=select-trigger, got: {t_attrs:?}"
        );
        assert!(
            t_attrs.iter().any(|(k, v)| k == "data-size" && v == "sm"),
            "expected data-size=sm, got: {t_attrs:?}"
        );

        let c_attrs = content_attrs.borrow();
        assert!(
            c_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "select-content"),
            "expected data-slot=select-content, got: {c_attrs:?}"
        );
        assert!(
            c_attrs
                .iter()
                .any(|(k, v)| k == "data-align-trigger" && v == "false"),
            "expected data-align-trigger=false for Popper, got: {c_attrs:?}"
        );
        let content_class = c_attrs
            .iter()
            .find_map(|(k, v)| (k == "class").then_some(v.as_str()))
            .expect("expected class attribute on SelectContent");
        let content_class_tokens: Vec<&str> = content_class.split_whitespace().collect();
        assert!(
            content_class_tokens.contains(&"overflow-hidden"),
            "expected overflow-hidden on SelectContent, got: {content_class}"
        );
        assert!(
            content_class_tokens.contains(&"outline-none"),
            "expected outline-none on SelectContent, got: {content_class}"
        );
        assert!(
            !content_class_tokens.contains(&"overflow-y-auto"),
            "SelectContent must not duplicate overflow-y-auto, got: {content_class}"
        );
        assert!(
            !content_class_tokens
                .iter()
                .any(|t| t.contains("translate-y-1") || t.contains("translate-x-1")),
            "Popper SelectContent must rely on side_offset without extra translate-1 double-gap, got: {content_class}"
        );
    }
}
