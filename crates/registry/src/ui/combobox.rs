//! Combobox autocomplete and multi-select chip components wrapping `monoxus::combobox`.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use monoxus::combobox::{ComboboxItemRenderState, use_combobox_context};
use monoxus::foundation::compose::{FloatingContentChildProps, merge_props, push_event_handler};
use monoxus::foundation::overlay::{
    DismissBehavior, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
use monoxus::foundation::shared::EscapeKeyDownEvent;

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::input_group::{
    InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize,
    InputGroupInput,
};

pub use monoxus::combobox::{
    ComboboxAutoHighlight, ComboboxFilterMode, ComboboxItemData, ComboboxMode,
};

/// Placement side for [`ComboboxContent`].
pub type ComboboxSide = PlacementSide;

/// Placement alignment for [`ComboboxContent`].
pub type ComboboxAlign = PlacementAlign;

static COMBOBOX_ANCHOR_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Stable DOM anchor reference returned by [`use_combobox_anchor`] for binding
/// [`ComboboxChips`] to [`ComboboxContent`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboboxAnchor {
    id: String,
}

impl ComboboxAnchor {
    /// Returns the deterministic DOM `id` shared between the anchor container and popup.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Allocates a stable [`ComboboxAnchor`] handle for connecting [`ComboboxChips`]
/// and [`ComboboxContent`].
pub fn use_combobox_anchor() -> ComboboxAnchor {
    use_hook(|| {
        let seq = COMBOBOX_ANCHOR_COUNTER.fetch_add(1, Ordering::Relaxed);
        ComboboxAnchor {
            id: format!("combobox-anchor-{seq}"),
        }
    })
}

const COMBOBOX_TRIGGER_BASE_CLASS: &str = "cn-combobox-trigger";
const COMBOBOX_TRIGGER_ICON_CLASS: &str = "cn-combobox-trigger-icon pointer-events-none";
const COMBOBOX_INPUT_WRAPPER_CLASS: &str = "w-auto";
const COMBOBOX_INPUT_TRIGGER_BUTTON_CLASS: &str =
    "group-has-data-[slot=combobox-clear]/input-group:hidden data-pressed:bg-transparent";
const COMBOBOX_CONTENT_BASE_CLASS: &str = "cn-combobox-content cn-combobox-content-logical cn-menu-target cn-menu-translucent group/combobox-content relative z-50 isolate max-h-(--monoxus-combobox-content-available-height) w-(--monoxus-combobox-anchor-width) max-w-(--monoxus-combobox-content-available-width) min-w-[calc(var(--monoxus-combobox-anchor-width)+--spacing(7))] origin-(--monoxus-combobox-content-transform-origin) data-[chips=true]:min-w-(--monoxus-combobox-anchor-width)";
const COMBOBOX_LIST_BASE_CLASS: &str = "cn-combobox-list overflow-y-auto overscroll-contain";
const COMBOBOX_ITEM_BASE_CLASS: &str = "cn-combobox-item relative flex w-full cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const COMBOBOX_ITEM_INDICATOR_CLASS: &str = "cn-combobox-item-indicator";
const COMBOBOX_LABEL_BASE_CLASS: &str = "cn-combobox-label";
const COMBOBOX_EMPTY_BASE_CLASS: &str = "cn-combobox-empty data-empty:flex";
const COMBOBOX_SEPARATOR_BASE_CLASS: &str = "cn-combobox-separator";
const COMBOBOX_CHIPS_BASE_CLASS: &str = "cn-combobox-chips";
const COMBOBOX_CHIP_BASE_CLASS: &str = "cn-combobox-chip has-disabled:pointer-events-none has-disabled:cursor-not-allowed has-disabled:opacity-50";
const COMBOBOX_CHIP_REMOVE_CLASS: &str = "cn-combobox-chip-remove";
const COMBOBOX_CHIPS_INPUT_BASE_CLASS: &str = "min-w-16 flex-1 outline-none";

/// Properties for [`Combobox`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub mode: ComboboxMode,
    #[props(default)]
    pub value: Option<Option<String>>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<Option<String>>>,
    #[props(default)]
    pub values: Option<Vec<String>>,
    #[props(default)]
    pub default_values: Option<Vec<String>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<String>>>,
    #[props(default, into)]
    pub input_value: Option<String>,
    #[props(default, into)]
    pub default_input_value: Option<String>,
    #[props(default)]
    pub on_input_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default = false)]
    pub loop_focus: bool,
    #[props(default)]
    pub items: Vec<ComboboxItemData>,
    #[props(default = false)]
    pub allow_deselect: bool,
    #[props(default = true)]
    pub should_filter: bool,
    #[props(default)]
    pub filter_mode: ComboboxFilterMode,
    #[props(default)]
    pub auto_highlight: ComboboxAutoHighlight,
    #[props(default = true)]
    pub highlight_item_on_hover: bool,
    #[props(default = true)]
    pub open_on_input_click: bool,
    #[props(default)]
    pub children: Element,
}

/// Root provider coordinating combobox state, filtering, keyboard navigation, and form integration.
#[component]
pub fn Combobox(props: ComboboxProps) -> Element {
    rsx! {
        monoxus::combobox::ComboboxRoot {
            id: props.id,
            mode: props.mode,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            values: props.values,
            default_values: props.default_values,
            on_values_change: props.on_values_change,
            input_value: props.input_value,
            default_input_value: props.default_input_value,
            on_input_value_change: props.on_input_value_change,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_complete: props.on_open_change_complete,
            on_focus_out: props.on_focus_out,
            disabled: props.disabled,
            required: props.required,
            invalid: props.invalid,
            aria_describedby: props.aria_describedby,
            name: props.name,
            form: props.form,
            loop_focus: props.loop_focus,
            items: props.items,
            allow_deselect: props.allow_deselect,
            should_filter: props.should_filter,
            filter_mode: props.filter_mode,
            auto_highlight: props.auto_highlight,
            highlight_item_on_hover: props.highlight_item_on_hover,
            open_on_input_click: props.open_on_input_click,
            {props.children}
        }
    }
}

/// Properties for [`ComboboxValue`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxValueProps {
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Displays the currently selected combobox value label(s) or a fallback placeholder.
#[component]
pub fn ComboboxValue(props: ComboboxValueProps) -> Element {
    let ctx = use_combobox_context();
    let registry = ctx.runtime.state.registry.read();

    let resolved_text = match ctx.runtime.mode() {
        ComboboxMode::Single => ctx
            .runtime
            .value()
            .map(|val| registry.label_for(&val).map(str::to_owned).unwrap_or(val)),
        ComboboxMode::Multiple => {
            let selected = ctx.runtime.values();
            if selected.is_empty() {
                None
            } else {
                let joined = selected
                    .into_iter()
                    .map(|val| registry.label_for(&val).map(str::to_owned).unwrap_or(val))
                    .collect::<Vec<_>>()
                    .join(", ");
                Some(joined)
            }
        }
    };

    let is_placeholder = resolved_text.is_none() && props.children.is_none();
    let display_text = resolved_text.or(props.placeholder).unwrap_or_default();

    let mut base = vec![Attribute::new("data-slot", "combobox-value", None, false)];
    if is_placeholder {
        base.push(Attribute::new("data-placeholder", "", None, false));
    }
    if let Some(ref class) = props.class {
        base.push(Attribute::new(
            "class",
            crate::utils::cn([class.as_str()]),
            None,
            false,
        ));
    }
    let merged = merge_props(base, props.attributes);

    rsx! {
        span {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "{display_text}"
            }
        }
    }
}

/// Properties for [`ComboboxTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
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

/// Button trigger toggling [`ComboboxContent`] with a trailing chevron icon.
#[component]
pub fn ComboboxTrigger(props: ComboboxTriggerProps) -> Element {
    let merged_class = crate::utils::cn2(COMBOBOX_TRIGGER_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "combobox-trigger", None, false)],
        props.attributes,
    );

    let has_child = props.child.is_some();

    rsx! {
        monoxus::combobox::ComboboxTrigger {
            id: props.id,
            disabled: props.disabled,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
            if !has_child {
                crate::icons::ChevronDown {
                    class: COMBOBOX_TRIGGER_ICON_CLASS,
                }
            }
        }
    }
}

/// Properties for [`ComboboxClear`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxClearProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Action button clearing the current combobox selection and input text.
#[component]
pub fn ComboboxClear(props: ComboboxClearProps) -> Element {
    let ctx = use_combobox_context();
    let clear_id = use_hook(|| format!("{}-clear", ctx.runtime.relationships().root_id()));
    let has_value = match ctx.runtime.mode() {
        ComboboxMode::Single => ctx.runtime.value().is_some(),
        ComboboxMode::Multiple => !ctx.runtime.values().is_empty(),
    } || !ctx.runtime.input_value().is_empty();

    if has_value {
        ctx.runtime.set_clear_id(Some(clear_id.clone()));
    } else {
        ctx.runtime.set_clear_id(None);
    }

    {
        let drop_rt = ctx.runtime.clone();
        use_drop(move || {
            drop_rt.set_clear_id(None);
        });
    }

    if !has_value {
        return rsx! {};
    }

    let effective_disabled = props.disabled || ctx.runtime.is_disabled();
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));

    let rt = ctx.runtime.clone();
    let user_on_click = props.on_click;
    let handle_click = EventHandler::new(move |evt: MouseEvent| {
        if !effective_disabled {
            match rt.mode_untracked() {
                ComboboxMode::Single => rt.set_value(None),
                ComboboxMode::Multiple => rt.set_values(Vec::new()),
            }
            rt.set_input_value(String::new(), true);
            rt.focus_input();
        }
        if let Some(handler) = user_on_click {
            handler.call(evt);
        }
    });

    let attributes = merge_props(
        vec![
            Attribute::new("id", clear_id, None, false),
            Attribute::new("data-slot", "combobox-clear", None, false),
            Attribute::new("aria-label", "Clear selection", None, false),
        ],
        props.attributes,
    );

    rsx! {
        InputGroupButton {
            variant: ButtonVariant::Ghost,
            size: InputGroupButtonSize::IconXs,
            disabled: effective_disabled,
            class: merged_class,
            on_click: handle_click,
            attributes: attributes,
            crate::icons::X {
                class: "pointer-events-none",
            }
        }
    }
}

/// Properties for [`ComboboxInput`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxInputProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub clear_on_deselect: bool,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default = true)]
    pub show_trigger: bool,
    #[props(default = false)]
    pub show_clear: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_input: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Text input composed with [`InputGroup`], optional [`ComboboxTrigger`], and optional [`ComboboxClear`].
#[component]
pub fn ComboboxInput(props: ComboboxInputProps) -> Element {
    let group_class = crate::utils::cn2(COMBOBOX_INPUT_WRAPPER_CLASS, props.class.as_deref());
    let disabled = props.disabled;

    rsx! {
        InputGroup {
            disabled: disabled,
            invalid: props.invalid.unwrap_or(false),
            class: group_class,
            monoxus::combobox::ComboboxInput {
                id: props.id,
                clear_on_deselect: props.clear_on_deselect,
                placeholder: props.placeholder,
                disabled: disabled,
                invalid: props.invalid,
                aria_describedby: props.aria_describedby,
                style: props.style,
                on_input: props.on_input,
                on_key_down: props.on_key_down,
                on_focus: props.on_focus,
                on_blur: props.on_blur,
                attributes: props.attributes,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        InputGroupInput {
                            attributes: attrs,
                        }
                    }
                }),
            }
            if props.show_trigger || props.show_clear {
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    if props.show_trigger {
                        InputGroupButton {
                            size: InputGroupButtonSize::IconXs,
                            variant: ButtonVariant::Ghost,
                            class: COMBOBOX_INPUT_TRIGGER_BUTTON_CLASS,
                            disabled: disabled,
                            child: Callback::new(move |mut btn_attrs: Vec<Attribute>| {
                                btn_attrs.retain(|attr| attr.name != "data-slot");
                                rsx! {
                                    ComboboxTrigger {
                                        disabled: disabled,
                                        attributes: btn_attrs,
                                    }
                                }
                            }),
                        }
                    }
                    if props.show_clear {
                        ComboboxClear {
                            disabled: disabled,
                        }
                    }
                }
            }
            {props.children}
        }
    }
}

/// Properties for [`ComboboxContent`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = PlacementSide::Bottom)]
    pub side: ComboboxSide,
    #[props(default = 6.0)]
    pub side_offset: f32,
    #[props(default = PlacementAlign::Start)]
    pub align: ComboboxAlign,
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
    #[props(default)]
    pub anchor: Option<ComboboxAnchor>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub escape_key_down_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub interact_outside_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<monoxus::combobox::ComboboxInteractOutsideEvent>>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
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

/// Portaled floating popup surface for [`Combobox`] options and filter results.
#[component]
pub fn ComboboxContent(props: ComboboxContentProps) -> Element {
    let has_chips_anchor = props.anchor.is_some();
    let resolved_anchor = props
        .anchor
        .as_ref()
        .map(|a| a.id().to_owned())
        .or(props.custom_anchor);
    let merged_class = crate::utils::cn2(COMBOBOX_CONTENT_BASE_CLASS, props.class.as_deref());

    let base = vec![
        Attribute::new("data-slot", "combobox-content", None, false),
        Attribute::new(
            "data-chips",
            if has_chips_anchor { "true" } else { "false" },
            None,
            false,
        ),
    ];
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::combobox::ComboboxPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::combobox::ComboboxContent {
                id: props.id,
                class: merged_class,
                style: props.style,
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
                custom_anchor: resolved_anchor,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                escape_key_down_behavior: props.escape_key_down_behavior,
                interact_outside_behavior: props.interact_outside_behavior,
                on_interact_outside: props.on_interact_outside,
                on_escape_key_down: props.on_escape_key_down,
                child: props.child,
                attributes: attributes,
                {props.children}
            }
        }
    }
}

/// Properties for [`ComboboxList`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxListProps {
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

/// Scrollable option viewport inside [`ComboboxContent`].
#[component]
pub fn ComboboxList(props: ComboboxListProps) -> Element {
    let merged_class = crate::utils::cn2(COMBOBOX_LIST_BASE_CLASS, props.class.as_deref());

    let base = vec![Attribute::new("data-slot", "combobox-list", None, false)];
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::combobox::ComboboxViewport {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ComboboxItem`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(into)]
    pub value: String,
    #[props(default, into)]
    pub label: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_highlight: Option<EventHandler<()>>,
    #[props(default)]
    pub on_unhighlight: Option<EventHandler<()>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<ComboboxItemRenderState, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Selectable option inside [`ComboboxList`] with a trailing check indicator when selected.
#[component]
pub fn ComboboxItem(props: ComboboxItemProps) -> Element {
    let merged_class = crate::utils::cn2(COMBOBOX_ITEM_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "combobox-item", None, false)],
        props.attributes,
    );

    let default_children = props.children;
    let render_children = props.render_children.unwrap_or_else(|| {
        Callback::new(move |state: ComboboxItemRenderState| {
            let body = default_children.clone();
            rsx! {
                {body}
                if state.selected {
                    span {
                        "data-slot": "combobox-item-indicator",
                        class: COMBOBOX_ITEM_INDICATOR_CLASS,
                        crate::icons::Check {
                            class: "pointer-events-none",
                        }
                    }
                }
            }
        })
    });

    rsx! {
        monoxus::combobox::ComboboxItem {
            id: props.id,
            value: props.value,
            label: props.label,
            disabled: props.disabled,
            on_highlight: props.on_highlight,
            on_unhighlight: props.on_unhighlight,
            class: merged_class,
            style: props.style,
            child: props.child,
            render_children: Some(render_children),
            attributes: attributes,
        }
    }
}

/// Properties for [`ComboboxGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub group_key: Option<String>,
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

/// Logical grouping of related [`ComboboxItem`] options.
#[component]
pub fn ComboboxGroup(props: ComboboxGroupProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "combobox-group", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::combobox::ComboboxGroup {
            id: props.id,
            group_key: props.group_key,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ComboboxLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxLabelProps {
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

/// Non-interactive heading labeling a [`ComboboxGroup`].
#[component]
pub fn ComboboxLabel(props: ComboboxLabelProps) -> Element {
    let merged_class = crate::utils::cn2(COMBOBOX_LABEL_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "combobox-label", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::combobox::ComboboxGroupHeading {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ComboboxCollection`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxCollectionProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Semantic wrapper grouping a dynamic collection of [`ComboboxItem`] elements.
#[component]
pub fn ComboboxCollection(props: ComboboxCollectionProps) -> Element {
    let mut base = vec![Attribute::new(
        "data-slot",
        "combobox-collection",
        None,
        false,
    )];
    if let Some(ref class) = props.class {
        base.push(Attribute::new(
            "class",
            crate::utils::cn([class.as_str()]),
            None,
            false,
        ));
    }
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ComboboxEmpty`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxEmptyProps {
    /// Explicit empty-state override. When omitted, reads the enclosing combobox registry count.
    #[props(default)]
    pub empty: Option<bool>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Empty-state message displayed inside [`ComboboxContent`] when no options match.
#[component]
pub fn ComboboxEmpty(props: ComboboxEmptyProps) -> Element {
    let merged_class = crate::utils::cn2(COMBOBOX_EMPTY_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "combobox-empty", None, false)],
        props.attributes,
    );

    if let Some(explicit_empty) = props.empty {
        if !explicit_empty {
            return rsx! {};
        }
        let merged = merge_props(
            vec![
                Attribute::new("role", "status", None, false),
                Attribute::new("data-combobox-empty", "", None, false),
                Attribute::new("data-empty", "", None, false),
                Attribute::new("class", merged_class, None, false),
            ],
            attributes,
        );
        return rsx! {
            div {
                ..merged,
                {props.children}
            }
        };
    }

    if try_consume_context::<monoxus::combobox::ComboboxContext>().is_some() {
        return rsx! {
            monoxus::combobox::ComboboxEmpty {
                class: merged_class,
                attributes: attributes,
                {props.children}
            }
        };
    }

    let merged = merge_props(
        vec![
            Attribute::new("role", "status", None, false),
            Attribute::new("data-combobox-empty", "", None, false),
            Attribute::new("data-empty", "", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        attributes,
    );
    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ComboboxSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxSeparatorProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual divider between option groups in [`ComboboxContent`].
#[component]
pub fn ComboboxSeparator(props: ComboboxSeparatorProps) -> Element {
    let merged_class = crate::utils::cn2(COMBOBOX_SEPARATOR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "combobox-separator",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::combobox::ComboboxSeparator {
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`ComboboxChips`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxChipsProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub anchor: Option<ComboboxAnchor>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Multi-select chip container holding [`ComboboxChip`] pills and [`ComboboxChipsInput`].
#[component]
pub fn ComboboxChips(props: ComboboxChipsProps) -> Element {
    let ctx = try_consume_context::<monoxus::combobox::ComboboxContext>();
    let fallback_id = use_hook(|| {
        ctx.as_ref()
            .map(|c| format!("{}-chips", c.runtime.relationships().root_id()))
    });
    let resolved_id = props
        .id
        .or_else(|| props.anchor.as_ref().map(|a| a.id().to_owned()))
        .or(fallback_id);

    let registered_boundary: std::rc::Rc<std::cell::RefCell<Option<String>>> =
        use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None)));
    if let (Some(c), Some(id)) = (ctx.as_ref(), resolved_id.as_ref()) {
        let mut cur = registered_boundary.borrow_mut();
        if cur.as_deref() != Some(id.as_str()) {
            if let Some(prev) = cur.replace(id.clone()) {
                c.runtime.unregister_dismiss_boundary(&prev);
            }
            c.runtime.register_dismiss_boundary(id.clone());
        }
    }
    {
        let drop_ctx = ctx.clone();
        let drop_reg = std::rc::Rc::clone(&registered_boundary);
        use_drop(move || {
            if let (Some(c), Some(id)) = (drop_ctx.as_ref(), drop_reg.borrow_mut().take()) {
                c.runtime.unregister_dismiss_boundary(&id);
            }
        });
    }

    let merged_class = crate::utils::cn2(COMBOBOX_CHIPS_BASE_CLASS, props.class.as_deref());

    let mut base = vec![
        Attribute::new("data-slot", "combobox-chips", None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    if let Some(id) = resolved_id {
        base.push(Attribute::new("id", id, None, false));
    }
    if let Some(ctx) = ctx {
        let rt = ctx.runtime.clone();
        push_event_handler(
            &mut base,
            "onclick",
            Some(EventHandler::new(move |_evt: MouseEvent| {
                if !rt.is_disabled_untracked() {
                    rt.focus_input();
                }
            })),
        );
    }
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ComboboxChip`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxChipProps {
    /// Option value represented by this chip; removed from the combobox runtime on remove click.
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default = true)]
    pub show_remove: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_remove: Option<EventHandler<MouseEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Selected value pill inside [`ComboboxChips`] with an optional remove button.
#[component]
pub fn ComboboxChip(props: ComboboxChipProps) -> Element {
    let ctx = try_consume_context::<monoxus::combobox::ComboboxContext>();
    let merged_class = crate::utils::cn2(COMBOBOX_CHIP_BASE_CLASS, props.class.as_deref());

    let mut base = vec![
        Attribute::new("data-slot", "combobox-chip", None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    if props.disabled {
        base.push(Attribute::new("data-disabled", "", None, false));
    }
    let merged = merge_props(base, props.attributes);

    let remove_value = props.value;
    let user_on_remove = props.on_remove;
    let disabled = props.disabled;
    let handle_remove = EventHandler::new(move |evt: MouseEvent| {
        evt.stop_propagation();
        if disabled {
            return;
        }
        if let (Some(ctx), Some(target)) = (ctx.as_ref(), remove_value.as_ref()) {
            match ctx.runtime.mode_untracked() {
                ComboboxMode::Multiple => {
                    let next: Vec<String> = ctx
                        .runtime
                        .values_untracked()
                        .into_iter()
                        .filter(|v| v != target)
                        .collect();
                    ctx.runtime.set_values(next);
                }
                ComboboxMode::Single => {
                    if ctx.runtime.value_untracked().as_deref() == Some(target.as_str()) {
                        ctx.runtime.set_value(None);
                    }
                }
            }
        }
        if let Some(handler) = user_on_remove {
            handler.call(evt);
        }
    });

    rsx! {
        span {
            ..merged,
            {props.children}
            if props.show_remove {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconXs,
                    disabled: props.disabled,
                    class: COMBOBOX_CHIP_REMOVE_CLASS,
                    on_click: handle_remove,
                    attributes: vec![
                        Attribute::new("data-slot", "combobox-chip-remove", None, false),
                        Attribute::new("aria-label", "Remove", None, false),
                    ],
                    crate::icons::X {
                        class: "pointer-events-none",
                    }
                }
            }
        }
    }
}

/// Properties for [`ComboboxChipsInput`].
#[derive(Clone, PartialEq, Props)]
pub struct ComboboxChipsInputProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub clear_on_deselect: bool,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_input: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Inline text input rendered inside [`ComboboxChips`] for multi-select filtering.
#[component]
pub fn ComboboxChipsInput(props: ComboboxChipsInputProps) -> Element {
    let merged_class = crate::utils::cn2(COMBOBOX_CHIPS_INPUT_BASE_CLASS, props.class.as_deref());
    let mut base = vec![Attribute::new(
        "data-slot",
        "combobox-chip-input",
        None,
        false,
    )];
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            evt.stop_propagation();
        })),
    );
    let attributes = merge_props(base, props.attributes);

    rsx! {
        monoxus::combobox::ComboboxInput {
            id: props.id,
            clear_on_deselect: props.clear_on_deselect,
            placeholder: props.placeholder,
            disabled: props.disabled,
            invalid: props.invalid,
            aria_describedby: props.aria_describedby,
            class: merged_class,
            style: props.style,
            on_input: props.on_input,
            on_key_down: props.on_key_down,
            on_focus: props.on_focus,
            on_blur: props.on_blur,
            child: props.child,
            attributes: attributes,
        }
    }
}

pub use self::{
    Combobox as Root,
    ComboboxProps as RootProps,
    ComboboxValue as Value,
    ComboboxValueProps as ValueProps,
    ComboboxTrigger as Trigger,
    ComboboxTriggerProps as TriggerProps,
    ComboboxClear as Clear,
    ComboboxClearProps as ClearProps,
    ComboboxInput as Input,
    ComboboxInputProps as InputProps,
    ComboboxContent as Content,
    ComboboxContentProps as ContentProps,
    ComboboxList as List,
    ComboboxListProps as ListProps,
    ComboboxItem as Item,
    ComboboxItemProps as ItemProps,
    ComboboxGroup as Group,
    ComboboxGroupProps as GroupProps,
    ComboboxLabel as Label,
    ComboboxLabelProps as LabelProps,
    ComboboxCollection as Collection,
    ComboboxCollectionProps as CollectionProps,
    ComboboxEmpty as Empty,
    ComboboxEmptyProps as EmptyProps,
    ComboboxSeparator as Separator,
    ComboboxSeparatorProps as SeparatorProps,
    ComboboxChips as Chips,
    ComboboxChipsProps as ChipsProps,
    ComboboxChip as Chip,
    ComboboxChipProps as ChipProps,
    ComboboxChipsInput as ChipsInput,
    ComboboxChipsInputProps as ChipsInputProps,
    use_combobox_anchor as use_anchor,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combobox_base_classes_include_structural_tokens() {
        let content_tokens: Vec<&str> = COMBOBOX_CONTENT_BASE_CLASS.split_whitespace().collect();
        assert!(content_tokens.contains(&"relative"));
        assert!(content_tokens.contains(&"z-50"));
        assert!(content_tokens.contains(&"isolate"));
        assert!(content_tokens.contains(&"max-h-(--monoxus-combobox-content-available-height)"));
        assert!(content_tokens.contains(&"w-(--monoxus-combobox-anchor-width)"));
        assert!(content_tokens.contains(&"max-w-(--monoxus-combobox-content-available-width)"));
        assert!(content_tokens.contains(&"origin-(--monoxus-combobox-content-transform-origin)"));

        let list_tokens: Vec<&str> = COMBOBOX_LIST_BASE_CLASS.split_whitespace().collect();
        assert!(list_tokens.contains(&"overflow-y-auto"));
        assert!(list_tokens.contains(&"overscroll-contain"));

        let item_tokens: Vec<&str> = COMBOBOX_ITEM_BASE_CLASS.split_whitespace().collect();
        assert!(item_tokens.contains(&"flex"));
        assert!(item_tokens.contains(&"select-none"));
        assert!(item_tokens.contains(&"data-disabled:pointer-events-none"));

        let chips_input_tokens: Vec<&str> =
            COMBOBOX_CHIPS_INPUT_BASE_CLASS.split_whitespace().collect();
        assert!(chips_input_tokens.contains(&"min-w-16"));
        assert!(chips_input_tokens.contains(&"flex-1"));
    }

    #[test]
    fn combobox_mounts_and_emits_data_slots_and_floating_child_props() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let content_attrs: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let content_capture = content_attrs.clone();

        let mut dom = VirtualDom::new_with_props(
            |content_out: Rc<RefCell<Vec<(String, String)>>>| {
                let anchor = use_combobox_anchor();
                rsx! {
                    Combobox {
                        mode: ComboboxMode::Multiple,
                        default_open: true,
                        default_values: vec!["next".to_string()],
                        items: vec![
                            ComboboxItemData::new("next", "Next.js", false),
                            ComboboxItemData::new("dioxus", "Dioxus", false),
                        ],
                        ComboboxChips {
                            anchor: Some(anchor.clone()),
                            ComboboxChip {
                                value: "next",
                                "Next.js"
                            }
                            ComboboxChipsInput {
                                placeholder: "Search frameworks..."
                            }
                        }
                        ComboboxContent {
                            anchor: Some(anchor),
                            portal_disabled: true,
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
                            ComboboxList {
                                ComboboxGroup {
                                    ComboboxLabel { "Frameworks" }
                                    ComboboxCollection {
                                        ComboboxItem { value: "next", label: "Next.js", "Next.js" }
                                        ComboboxSeparator {}
                                        ComboboxItem { value: "dioxus", label: "Dioxus", "Dioxus" }
                                    }
                                }
                                ComboboxEmpty { "No frameworks found." }
                            }
                        }
                    }
                }
            },
            content_capture,
        );
        dom.rebuild_in_place();

        let c_attrs = content_attrs.borrow();
        assert!(
            c_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "combobox-content"),
            "expected data-slot=combobox-content, got: {c_attrs:?}"
        );
        assert!(
            c_attrs
                .iter()
                .any(|(k, v)| k == "data-chips" && v == "true"),
            "expected data-chips=true when anchor is set, got: {c_attrs:?}"
        );
    }

    #[test]
    fn combobox_input_renders_with_trigger_and_clear() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Combobox {
                    default_value: "dioxus",
                    items: vec![ComboboxItemData::new("dioxus", "Dioxus", false)],
                    ComboboxInput {
                        placeholder: "Select a framework...",
                        show_trigger: true,
                        show_clear: true,
                    }
                    ComboboxValue {
                        placeholder: "None"
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if *name == "data-slot" && val == "combobox-trigger"
            )),
            "ComboboxInput must preserve data-slot=combobox-trigger on ComboboxTrigger"
        );
    }

    #[test]
    fn combobox_filtering_drives_empty_state_and_should_filter_opt_out() {
        use std::cell::Cell;
        use std::rc::Rc;

        fn has_attr(mutations: &dioxus::core::Mutations, target_name: &str, target_val: &str) -> bool {
            mutations.edits.iter().any(|edit| {
                matches!(
                    edit,
                    dioxus::core::Mutation::SetAttribute {
                        name,
                        value: dioxus::core::AttributeValue::Text(val),
                        ..
                    } if *name == target_name && val == target_val
                )
            })
        }

        // 1. Non-matching query hides items and mounts ComboboxEmpty with data-empty="".
        let empty_probe = Rc::new(Cell::new((false, 99usize)));
        let empty_probe_dom = empty_probe.clone();
        let mut dom_empty = VirtualDom::new_with_props(
            |probe: Rc<Cell<(bool, usize)>>| {
                #[component]
                fn EmptyProbe(probe: Rc<Cell<(bool, usize)>>) -> Element {
                    let ctx = use_combobox_context();
                    probe.set((ctx.runtime.is_empty(), ctx.runtime.visible_item_count()));
                    rsx! {}
                }
                rsx! {
                    Combobox {
                        default_open: true,
                        default_input_value: "zzz-no-match",
                        auto_highlight: ComboboxAutoHighlight::InputChange,
                        filter_mode: ComboboxFilterMode::Contains,
                        items: vec![
                            ComboboxItemData::new("next", "Next.js", false),
                            ComboboxItemData::new("dioxus", "Dioxus", false),
                        ],
                        ComboboxContent {
                            portal_disabled: true,
                            ComboboxList {
                                EmptyProbe { probe }
                                ComboboxItem { value: "next", label: "Next.js", "Next.js" }
                                ComboboxItem { value: "dioxus", label: "Dioxus", "Dioxus" }
                                ComboboxEmpty { "No frameworks found." }
                            }
                        }
                    }
                }
            },
            empty_probe_dom,
        );
        let mut muts_empty = dioxus::core::Mutations::default();
        dom_empty.rebuild(&mut muts_empty);
        for _ in 0..4 {
            dom_empty.process_events();
            dom_empty.render_immediate(&mut dioxus::core::Mutations::default());
        }
        assert!(
            has_attr(&muts_empty, "data-slot", "combobox-empty"),
            "expected ComboboxEmpty to mount when query matches zero items"
        );
        assert!(
            has_attr(&muts_empty, "data-empty", ""),
            "expected data-empty attribute on empty combobox"
        );
        assert_eq!(
            empty_probe.get(),
            (true, 0),
            "filtered combobox must remain empty after item registration effects"
        );

        // 2. `should_filter: false` keeps items visible and clears empty state once items register.
        let unfiltered_probe = Rc::new(Cell::new((true, 0usize)));
        let unfiltered_probe_dom = unfiltered_probe.clone();
        let mut dom_unfiltered = VirtualDom::new_with_props(
            |probe: Rc<Cell<(bool, usize)>>| {
                #[component]
                fn UnfilteredProbe(probe: Rc<Cell<(bool, usize)>>) -> Element {
                    let ctx = use_combobox_context();
                    probe.set((ctx.runtime.is_empty(), ctx.runtime.visible_item_count()));
                    rsx! {}
                }
                rsx! {
                    Combobox {
                        default_open: true,
                        default_input_value: "zzz-no-match",
                        should_filter: false,
                        items: vec![ComboboxItemData::new("dioxus", "Dioxus", false)],
                        ComboboxContent {
                            portal_disabled: true,
                            ComboboxList {
                                UnfilteredProbe { probe }
                                ComboboxItem { value: "dioxus", label: "Dioxus", "Dioxus" }
                                ComboboxEmpty { "No frameworks found." }
                            }
                        }
                    }
                }
            },
            unfiltered_probe_dom,
        );
        dom_unfiltered.rebuild_in_place();
        let mut last_muts = dioxus::core::Mutations::default();
        for _ in 0..4 {
            dom_unfiltered.process_events();
            last_muts = dioxus::core::Mutations::default();
            dom_unfiltered.render_immediate(&mut last_muts);
        }
        assert_eq!(
            unfiltered_probe.get(),
            (false, 1),
            "should_filter=false must keep registered item visible and is_empty() == false"
        );
        assert!(
            !has_attr(&last_muts, "data-slot", "combobox-empty"),
            "ComboboxEmpty must not remain mounted after item registration when should_filter=false"
        );
    }

    #[test]
    fn combobox_clear_hides_when_empty_and_trigger_guards_chevron_with_child() {
        fn has_attr(mutations: &dioxus::core::Mutations, target_name: &str, target_val: &str) -> bool {
            mutations.edits.iter().any(|edit| {
                matches!(
                    edit,
                    dioxus::core::Mutation::SetAttribute {
                        name,
                        value: dioxus::core::AttributeValue::Text(val),
                        ..
                    } if *name == target_name && val == target_val
                )
            })
        }

        // Empty combobox: ComboboxClear must not render data-slot="combobox-clear".
        let mut dom_empty = VirtualDom::new(|| {
            rsx! {
                Combobox {
                    items: vec![ComboboxItemData::new("dioxus", "Dioxus", false)],
                    ComboboxInput {
                        show_trigger: true,
                        show_clear: true,
                    }
                }
            }
        });
        let mut muts_empty = dioxus::core::Mutations::default();
        dom_empty.rebuild(&mut muts_empty);
        assert!(
            !has_attr(&muts_empty, "data-slot", "combobox-clear"),
            "ComboboxClear must not render when both value and input_value are empty"
        );

        // Populated combobox: ComboboxClear renders data-slot="combobox-clear".
        let mut dom_filled = VirtualDom::new(|| {
            rsx! {
                Combobox {
                    default_value: "dioxus",
                    items: vec![ComboboxItemData::new("dioxus", "Dioxus", false)],
                    ComboboxInput {
                        show_trigger: true,
                        show_clear: true,
                    }
                }
            }
        });
        let mut muts_filled = dioxus::core::Mutations::default();
        dom_filled.rebuild(&mut muts_filled);
        assert!(
            has_attr(&muts_filled, "data-slot", "combobox-clear"),
            "ComboboxClear must render when selection/input is non-empty"
        );

        // ComboboxTrigger with `child: Some(...)` must not inject ChevronDown icon class.
        let mut dom_child = VirtualDom::new(|| {
            rsx! {
                Combobox {
                    ComboboxTrigger {
                        child: Callback::new(|attrs: Vec<Attribute>| {
                            rsx! { button { ..attrs, "Custom Trigger" } }
                        }),
                    }
                }
            }
        });
        let mut muts_child = dioxus::core::Mutations::default();
        dom_child.rebuild(&mut muts_child);
        assert!(
            !muts_child.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "class" && val.contains("cn-combobox-trigger-icon")
            )),
            "ComboboxTrigger must omit default ChevronDown when props.child is Some"
        );
    }
}
