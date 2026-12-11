#![forbid(unsafe_code)]

//! Input group component family (`InputGroup`, `InputGroupAddon`, `InputGroupButton`,
//! `InputGroupText`, `InputGroupInput`, `InputGroupTextarea`).

use std::rc::Rc;

use dioxus::prelude::*;
use monoxus::foundation::compose::{merge_props, push_event_handler};

use crate::ui::button::{Button, ButtonSize, ButtonType, ButtonVariant};
use crate::ui::input::Input;
use crate::ui::textarea::Textarea;
use crate::utils::cn;

const INPUT_GROUP_BASE_CLASS: &str = "group/input-group cn-input-group relative flex w-full min-w-0 items-center outline-none has-[>textarea]:h-auto";
const INPUT_GROUP_ADDON_BASE_CLASS: &str =
    "cn-input-group-addon flex cursor-text items-center justify-center select-none";
const INPUT_GROUP_BUTTON_BASE_CLASS: &str = "cn-input-group-button flex items-center shadow-none";
const INPUT_GROUP_TEXT_BASE_CLASS: &str =
    "cn-input-group-text flex items-center [&_svg]:pointer-events-none";
const INPUT_GROUP_INPUT_BASE_CLASS: &str = "cn-input-group-input flex-1";
const INPUT_GROUP_TEXTAREA_BASE_CLASS: &str = "cn-input-group-textarea flex-1 resize-none";
const INPUT_GROUP_ROOT_SELECTOR: &str = "[data-slot=\"input-group\"]";
const INPUT_GROUP_CONTROL_SELECTOR: &str = "[data-slot=\"input-group-control\"]";
const INPUT_GROUP_FALLBACK_CONTROL_SELECTOR: &str = "input, textarea";

fn should_skip_addon_focus(target: Option<&oxidase::Element>) -> bool {
    target.is_some_and(|el| el.closest("button").is_some())
}

fn find_fallback_control(target: Option<&oxidase::Element>) -> Option<oxidase::Element> {
    let group = target?.closest(INPUT_GROUP_ROOT_SELECTOR)?;
    group
        .query_selector(INPUT_GROUP_CONTROL_SELECTOR)
        .or_else(|| group.query_selector(INPUT_GROUP_FALLBACK_CONTROL_SELECTOR))
}

/// Shared context provided by [`InputGroup`] so [`InputGroupAddon`] clicks can focus
/// the mounted [`InputGroupInput`] or [`InputGroupTextarea`] control on both Web and Blitz.
#[derive(Clone, Copy)]
pub struct InputGroupContext {
    pub control: Signal<Option<Rc<MountedData>>>,
}

fn cached_input_group_base(
    has_block_addon: bool,
    has_textarea: bool,
    invalid: bool,
) -> &'static str {
    static CACHE: [std::sync::OnceLock<String>; 8] = [const { std::sync::OnceLock::new() }; 8];
    let idx =
        ((has_block_addon as usize) << 2) | ((has_textarea as usize) << 1) | (invalid as usize);
    CACHE[idx]
        .get_or_init(|| {
            cn([
                INPUT_GROUP_BASE_CLASS,
                if has_block_addon {
                    "h-auto flex-col"
                } else {
                    ""
                },
                if has_textarea { "h-auto" } else { "" },
                if invalid {
                    "border-destructive ring-3 ring-destructive/20 dark:ring-destructive/40"
                } else {
                    ""
                },
            ])
        })
        .as_str()
}

fn input_group_class(
    has_block_addon: bool,
    has_textarea: bool,
    invalid: bool,
    class: Option<&str>,
) -> String {
    let idx =
        ((has_block_addon as usize) << 2) | ((has_textarea as usize) << 1) | (invalid as usize);
    let base = cached_input_group_base(has_block_addon, has_textarea, invalid);
    let Some(extra) = class.map(str::trim).filter(|s| !s.is_empty()) else {
        return base.to_owned();
    };
    thread_local! {
        static CACHE: std::cell::RefCell<Option<(usize, String, String)>> =
            const { std::cell::RefCell::new(None) };
    }
    CACHE.with(|cache| {
        if let Some((cached_idx, cached_extra, cached_merged)) = cache.borrow().as_ref() {
            if *cached_idx == idx && cached_extra == extra {
                return cached_merged.clone();
            }
        }
        let merged = crate::utils::cn2(base, Some(extra));
        *cache.borrow_mut() = Some((idx, extra.to_owned(), merged.clone()));
        merged
    })
}

/// Properties for [`InputGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct InputGroupProps {
    /// Blitz `has-[>[data-align=block-*]]` mitigation: applies `h-auto flex-col`.
    #[props(default = false)]
    pub has_block_addon: bool,
    /// Blitz `has-[>textarea]` mitigation: applies `h-auto`.
    #[props(default = false)]
    pub has_textarea: bool,
    /// Marks the input group as disabled (`data-disabled="true"`).
    #[props(default = false)]
    pub disabled: bool,
    /// Blitz `has-[[data-slot][aria-invalid=true]]` mitigation: applies destructive border/ring
    /// and emits `data-invalid="true"`.
    #[props(default = false)]
    pub invalid: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Input group contents.
    #[props(default)]
    pub children: Element,
}

/// Groups an input or textarea with leading/trailing/block addons and inline actions.
#[component]
pub fn InputGroup(props: InputGroupProps) -> Element {
    let control = use_signal(|| None::<Rc<MountedData>>);
    use_context_provider(|| InputGroupContext { control });

    let merged_class = input_group_class(
        props.has_block_addon,
        props.has_textarea,
        props.invalid,
        props.class.as_deref(),
    );

    let mut base = vec![
        Attribute::new("data-slot", "input-group", None, false),
        Attribute::new("role", "group", None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    if props.disabled {
        base.push(Attribute::new("data-disabled", "true", None, false));
    }
    if props.invalid {
        base.push(Attribute::new("data-invalid", "true", None, false));
    }

    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Alignment options for [`InputGroupAddon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputGroupAddonAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

impl InputGroupAddonAlign {
    /// Returns the canonical `data-align` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
            Self::BlockStart => "block-start",
            Self::BlockEnd => "block-end",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::InlineStart => 0,
            Self::InlineEnd => 1,
            Self::BlockStart => 2,
            Self::BlockEnd => 3,
        }
    }

    /// Returns the alignment classes for this addon position.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::InlineStart => "cn-input-group-addon-align-inline-start order-first",
            Self::InlineEnd => "cn-input-group-addon-align-inline-end order-last",
            Self::BlockStart => {
                "cn-input-group-addon-align-block-start order-first w-full justify-start"
            }
            Self::BlockEnd => {
                "cn-input-group-addon-align-block-end order-last w-full justify-start"
            }
        }
    }
}

fn cached_input_group_addon_base(align: InputGroupAddonAlign, has_button: bool) -> &'static str {
    static CACHE: [std::sync::OnceLock<String>; 8] = [const { std::sync::OnceLock::new() }; 8];
    let idx = (align.index() << 1) | (has_button as usize);
    CACHE[idx]
        .get_or_init(|| {
            let button_offset = match (align, has_button) {
                (InputGroupAddonAlign::InlineStart, true) => "-ms-1",
                (InputGroupAddonAlign::InlineEnd, true) => "-me-1",
                _ => "",
            };
            cn([INPUT_GROUP_ADDON_BASE_CLASS, align.cn_class(), button_offset])
        })
        .as_str()
}

/// Computes the merged Tailwind class list for [`InputGroupAddon`].
#[must_use]
pub fn input_group_addon_variants(align: InputGroupAddonAlign, class: Option<&str>) -> String {
    crate::utils::cn2(cached_input_group_addon_base(align, false), class)
}

fn input_group_addon_class(
    align: InputGroupAddonAlign,
    has_button: bool,
    class: Option<&str>,
) -> String {
    crate::utils::cn2(cached_input_group_addon_base(align, has_button), class)
}

/// Properties for [`InputGroupAddon`].
#[derive(Clone, PartialEq, Props)]
pub struct InputGroupAddonProps {
    /// Placement of the addon relative to the input control.
    #[props(default)]
    pub align: InputGroupAddonAlign,
    /// Blitz `has-[>button]` mitigation: applies inline negative margin offset.
    #[props(default = false)]
    pub has_button: bool,
    /// Optional click handler invoked after delegating focus to the group control.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Addon contents.
    #[props(default)]
    pub children: Element,
}

/// Addon container inside an [`InputGroup`] that focuses the group's control when clicked.
#[component]
pub fn InputGroupAddon(props: InputGroupAddonProps) -> Element {
    let ctx = try_use_context::<InputGroupContext>();
    let user_on_click = props.on_click;
    let merged_class =
        input_group_addon_class(props.align, props.has_button, props.class.as_deref());

    let mut base = vec![
        Attribute::new("role", "group", None, false),
        Attribute::new("data-slot", "input-group-addon", None, false),
        Attribute::new("data-align", props.align.as_str(), None, false),
        Attribute::new("class", merged_class, None, false),
    ];

    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            let target = oxidase::dom::mouse_event_target(&evt.data());
            if !should_skip_addon_focus(target.as_ref()) {
                if let Some(mounted) = ctx.and_then(|ctx| ctx.control.read().clone()) {
                    spawn(async move {
                        let _ = mounted.set_focus(true).await;
                    });
                } else if let Some(control) = find_fallback_control(target.as_ref()) {
                    let _ = control.focus_sync();
                }
            }
            if let Some(handler) = user_on_click {
                handler.call(evt);
            }
        })),
    );

    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Compact size variants for [`InputGroupButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputGroupButtonSize {
    #[default]
    Xs,
    Sm,
    IconXs,
    IconSm,
}

impl InputGroupButtonSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::Xs => 0,
            Self::Sm => 1,
            Self::IconXs => 2,
            Self::IconSm => 3,
        }
    }

    /// Returns the `.cn-*` size marker token for this button size.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Xs => "cn-input-group-button-size-xs",
            Self::Sm => "cn-input-group-button-size-sm",
            Self::IconXs => "cn-input-group-button-size-icon-xs",
            Self::IconSm => "cn-input-group-button-size-icon-sm",
        }
    }
}

fn cached_input_group_button_base(size: InputGroupButtonSize) -> &'static str {
    static CACHE: [std::sync::OnceLock<String>; 4] = [const { std::sync::OnceLock::new() }; 4];
    CACHE[size.index()]
        .get_or_init(|| cn([INPUT_GROUP_BUTTON_BASE_CLASS, size.cn_class()]))
        .as_str()
}

/// Computes the merged Tailwind class list for [`InputGroupButton`].
#[must_use]
pub fn input_group_button_variants(size: InputGroupButtonSize, class: Option<&str>) -> String {
    crate::utils::cn2(cached_input_group_button_base(size), class)
}

/// Properties for [`InputGroupButton`].
#[derive(Clone, PartialEq, Props)]
pub struct InputGroupButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub gui_test_id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ButtonVariant::Ghost)]
    pub variant: ButtonVariant,
    #[props(default)]
    pub size: InputGroupButtonSize,
    #[props(default = ButtonType::Button)]
    pub r#type: ButtonType,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub pending: bool,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub target: Option<String>,
    #[props(default, into)]
    pub rel: Option<String>,
    #[props(default)]
    pub on_press: Option<EventHandler<()>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Compact button rendered inside an [`InputGroupAddon`].
///
/// Stops click propagation so clicking the button does not trigger the parent
/// [`InputGroupAddon`]'s click-to-focus handler.
#[component]
pub fn InputGroupButton(props: InputGroupButtonProps) -> Element {
    let merged_class = input_group_button_variants(props.size, props.class.as_deref());
    let user_on_click = props.on_click;
    let on_click = EventHandler::new(move |evt: MouseEvent| {
        evt.stop_propagation();
        if let Some(handler) = user_on_click {
            handler.call(evt);
        }
    });

    let attributes = merge_props(
        vec![Attribute::new(
            "data-size",
            props.size.as_str(),
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        Button {
            id: props.id,
            gui_test_id: props.gui_test_id,
            class: merged_class,
            style: props.style,
            variant: props.variant,
            size: ButtonSize::Default,
            r#type: props.r#type,
            disabled: props.disabled,
            pending: props.pending,
            href: props.href,
            target: props.target,
            rel: props.rel,
            on_press: props.on_press,
            on_click: on_click,
            on_key_down: props.on_key_down,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`InputGroupText`].
#[derive(Clone, PartialEq, Props)]
pub struct InputGroupTextProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the rendered `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Text or icon contents.
    #[props(default)]
    pub children: Element,
}

/// Static text or icon label rendered inside an [`InputGroupAddon`].
#[component]
pub fn InputGroupText(props: InputGroupTextProps) -> Element {
    let merged_class = crate::utils::cn2(INPUT_GROUP_TEXT_BASE_CLASS, props.class.as_deref());
    let merged = merge_props(
        vec![Attribute::new("class", merged_class, None, false)],
        props.attributes,
    );

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`InputGroupInput`].
#[derive(Clone, PartialEq, Props)]
pub struct InputGroupInputProps {
    /// Optional explicit element `id`. Coordinates with enclosing `<Field>` labels when present.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// HTML input `type` attribute.
    #[props(default, into)]
    pub r#type: Option<String>,
    /// Additional `<input>` and global HTML attributes forwarded to [`Input`].
    #[props(extends = input, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Borderless [`Input`] bound to an enclosing [`InputGroup`] for addon click-to-focus delegation.
#[component]
pub fn InputGroupInput(props: InputGroupInputProps) -> Element {
    let ctx = try_use_context::<InputGroupContext>();
    let merged_class = crate::utils::cn2(INPUT_GROUP_INPUT_BASE_CLASS, props.class.as_deref());

    let mut slot_attrs = vec![Attribute::new(
        "data-slot",
        "input-group-control",
        None,
        false,
    )];
    if let Some(mut ctx) = ctx {
        push_event_handler(
            &mut slot_attrs,
            "onmounted",
            Some(EventHandler::new(move |evt: MountedEvent| {
                ctx.control.set(Some(evt.data()));
            })),
        );
    }

    let attributes = merge_props(slot_attrs, props.attributes);

    rsx! {
        Input {
            id: props.id,
            class: merged_class,
            r#type: props.r#type,
            attributes: attributes,
        }
    }
}

/// Properties for [`InputGroupTextarea`].
#[derive(Clone, PartialEq, Props)]
pub struct InputGroupTextareaProps {
    /// Optional explicit element `id`. Coordinates with enclosing `<Field>` labels when present.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Explicit visible text rows for Web + Blitz parity.
    #[props(default)]
    pub rows: Option<u32>,
    /// Additional `<textarea>` and global HTML attributes forwarded to [`Textarea`].
    #[props(extends = textarea, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Borderless [`Textarea`] bound to an enclosing [`InputGroup`] for addon click-to-focus delegation.
#[component]
pub fn InputGroupTextarea(props: InputGroupTextareaProps) -> Element {
    let ctx = try_use_context::<InputGroupContext>();
    let merged_class = crate::utils::cn2(INPUT_GROUP_TEXTAREA_BASE_CLASS, props.class.as_deref());

    let mut slot_attrs = vec![Attribute::new(
        "data-slot",
        "input-group-control",
        None,
        false,
    )];
    if let Some(mut ctx) = ctx {
        push_event_handler(
            &mut slot_attrs,
            "onmounted",
            Some(EventHandler::new(move |evt: MountedEvent| {
                ctx.control.set(Some(evt.data()));
            })),
        );
    }

    let attributes = merge_props(slot_attrs, props.attributes);

    rsx! {
        Textarea {
            id: props.id,
            class: merged_class,
            rows: props.rows,
            attributes: attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_group_enums_and_variant_helpers() {
        assert_eq!(
            InputGroupAddonAlign::default(),
            InputGroupAddonAlign::InlineStart
        );
        assert_eq!(InputGroupAddonAlign::InlineStart.as_str(), "inline-start");
        assert_eq!(InputGroupAddonAlign::InlineEnd.as_str(), "inline-end");
        assert_eq!(InputGroupAddonAlign::BlockStart.as_str(), "block-start");
        assert_eq!(InputGroupAddonAlign::BlockEnd.as_str(), "block-end");

        assert_eq!(InputGroupButtonSize::default(), InputGroupButtonSize::Xs);
        assert_eq!(InputGroupButtonSize::Xs.as_str(), "xs");
        assert_eq!(InputGroupButtonSize::Sm.as_str(), "sm");
        assert_eq!(InputGroupButtonSize::IconXs.as_str(), "icon-xs");
        assert_eq!(InputGroupButtonSize::IconSm.as_str(), "icon-sm");

        let block_start =
            input_group_addon_variants(InputGroupAddonAlign::BlockStart, Some("tracking-wide"));
        let tokens: Vec<&str> = block_start.split_whitespace().collect();
        assert!(tokens.contains(&"flex"), "got: {block_start}");
        assert!(tokens.contains(&"order-first"), "got: {block_start}");
        assert!(tokens.contains(&"w-full"), "got: {block_start}");
        assert!(tokens.contains(&"tracking-wide"), "got: {block_start}");

        let btn = input_group_button_variants(InputGroupButtonSize::IconXs, Some("tracking-tight"));
        let btn_tokens: Vec<&str> = btn.split_whitespace().collect();
        assert!(btn_tokens.contains(&"flex"), "got: {btn}");
        assert!(btn_tokens.contains(&"shadow-none"), "got: {btn}");
        assert!(btn_tokens.contains(&"tracking-tight"), "got: {btn}");
    }

    #[test]
    fn input_group_blitz_mitigation_classes() {
        let base = input_group_class(false, false, false, None);
        let base_tokens: Vec<&str> = base.split_whitespace().collect();
        assert!(base_tokens.contains(&"flex"), "got: {base}");
        assert!(!base_tokens.contains(&"flex-col"), "got: {base}");
        assert!(!base_tokens.contains(&"border-destructive"), "got: {base}");

        let block_invalid = input_group_class(true, true, true, None);
        let tokens: Vec<&str> = block_invalid.split_whitespace().collect();
        assert!(tokens.contains(&"h-auto"), "got: {block_invalid}");
        assert!(tokens.contains(&"flex-col"), "got: {block_invalid}");
        assert!(
            tokens.contains(&"border-destructive"),
            "got: {block_invalid}"
        );

        let addon_start = input_group_addon_class(InputGroupAddonAlign::InlineStart, true, None);
        assert!(
            addon_start.split_whitespace().any(|t| t == "-ms-1"),
            "got: {addon_start}"
        );

        let addon_end = input_group_addon_class(InputGroupAddonAlign::InlineEnd, true, None);
        assert!(
            addon_end.split_whitespace().any(|t| t == "-me-1"),
            "got: {addon_end}"
        );
    }

    #[test]
    fn input_group_button_emits_data_size_override() {
        use std::cell::RefCell;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    InputGroup {
                        InputGroupAddon {
                            InputGroupButton {
                                size: InputGroupButtonSize::IconSm,
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    let mut out = captured.borrow_mut();
                                    for attr in &attrs {
                                        if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                            out.push((attr.name.to_string(), val.clone()));
                                        }
                                    }
                                    rsx! { button { ..attrs } }
                                }),
                            }
                        }
                    }
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-size" && v == "icon-sm"),
            "expected data-size=icon-sm, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-variant" && v == "ghost"),
            "expected default ghost variant, got: {attrs:?}"
        );
    }

    #[test]
    fn input_group_addon_focus_helpers_and_custom_control_mount() {
        assert!(!should_skip_addon_focus(None));
        assert!(find_fallback_control(None).is_none());
        assert_eq!(INPUT_GROUP_ROOT_SELECTOR, "[data-slot=\"input-group\"]");
        assert_eq!(
            INPUT_GROUP_CONTROL_SELECTOR,
            "[data-slot=\"input-group-control\"]"
        );

        let mut dom = VirtualDom::new(|| {
            rsx! {
                InputGroup {
                    textarea { "data-slot": "input-group-control" }
                    InputGroupAddon {
                        button { r#type: "button", "Action" }
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
