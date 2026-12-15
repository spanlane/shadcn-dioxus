//! One-time passcode (OTP) input components wrapping `monoxus::pin_input`.

use dioxus::prelude::*;
use monoxus::foundation::compose::{collect_user_attrs, merge_props};

use crate::icons::Minus;

pub use monoxus::pin_input::{
    PinInputAutoComplete, PinInputMode, PinInputPattern, PinInputTextAlign,
};

const INPUT_OTP_BASE_CLASS: &str =
    "cn-input-otp flex items-center has-disabled:opacity-50 data-disabled:opacity-50";
const INPUT_OTP_INPUT_BASE_CLASS: &str = "cn-input-otp-input disabled:cursor-not-allowed";
const INPUT_OTP_GROUP_BASE_CLASS: &str = "cn-input-otp-group flex items-center";
const INPUT_OTP_GROUP_INVALID_CLASS: &str =
    "border-destructive ring-destructive/20 dark:ring-destructive/40 ring-3";
const INPUT_OTP_SLOT_BASE_CLASS: &str =
    "cn-input-otp-slot pointer-events-none relative flex items-center justify-center data-[active=true]:z-10";
const INPUT_OTP_CARET_CLASS: &str =
    "cn-input-otp-caret pointer-events-none absolute inset-0 flex items-center justify-center";
const INPUT_OTP_CARET_LINE_CLASS: &str =
    "cn-input-otp-caret-line animate-caret-blink bg-foreground h-4 w-px duration-1000";
const INPUT_OTP_SEPARATOR_BASE_CLASS: &str = "cn-input-otp-separator flex items-center";

/// Properties for [`InputOTP`].
#[derive(Clone, PartialEq, Props)]
pub struct InputOTPProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub input_id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub container_class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_complete: Option<EventHandler<String>>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub paste_transformer: Option<Callback<String, String>>,
    #[props(default = 6)]
    pub max_length: usize,
    #[props(default)]
    pub pattern: PinInputPattern,
    #[props(default)]
    pub text_align: PinInputTextAlign,
    #[props(default)]
    pub input_mode: PinInputMode,
    #[props(default)]
    pub autocomplete: PinInputAutoComplete,
    #[props(default = false)]
    pub mask: bool,
    #[props(default = '•')]
    pub mask_char: char,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub aria_label: Option<String>,
    #[props(default = false)]
    pub auto_focus: bool,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Accessible one-time passcode input root wrapping `monoxus::pin_input::PinInputRoot`.
#[component]
pub fn InputOTP(props: InputOTPProps) -> Element {
    let merged_container_class =
        crate::utils::cn2(INPUT_OTP_BASE_CLASS, props.container_class.as_deref());
    let merged_input_class =
        crate::utils::cn2(INPUT_OTP_INPUT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "input-otp", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::pin_input::PinInputRoot {
            id: props.id,
            input_id: props.input_id,
            class: merged_container_class,
            input_class: merged_input_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            on_complete: props.on_complete,
            on_blur: props.on_blur,
            on_focus: props.on_focus,
            paste_transformer: props.paste_transformer,
            max_length: props.max_length,
            pattern: props.pattern,
            text_align: props.text_align,
            input_mode: props.input_mode,
            autocomplete: props.autocomplete,
            mask: props.mask,
            mask_char: props.mask_char,
            disabled: props.disabled,
            read_only: props.read_only,
            required: props.required,
            invalid: props.invalid,
            aria_describedby: props.aria_describedby,
            aria_labelledby: props.aria_labelledby,
            aria_label: props.aria_label,
            auto_focus: props.auto_focus,
            placeholder: props.placeholder,
            name: props.name,
            form: props.form,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`InputOTPGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct InputOTPGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Visual grouping container for [`InputOTPSlot`] items.
#[component]
pub fn InputOTPGroup(props: InputOTPGroupProps) -> Element {
    let is_invalid =
        monoxus::pin_input::try_use_pin_input_context().is_some_and(|ctx| (ctx.runtime.invalid)());
    let merged_class = crate::utils::cn([
        INPUT_OTP_GROUP_BASE_CLASS,
        if is_invalid {
            INPUT_OTP_GROUP_INVALID_CLASS
        } else {
            ""
        },
        props.class.as_deref().unwrap_or_default(),
    ]);

    let mut base = Vec::with_capacity(3);
    if let Some(id) = props.id {
        base.push(Attribute::new("id", id, None, false));
    }
    base.push(Attribute::new("data-slot", "input-otp-group", None, false));
    if is_invalid {
        base.push(Attribute::new("aria-invalid", "true", None, false));
    }
    let user = collect_user_attrs(Some(merged_class), props.style, props.attributes);
    let merged = merge_props(base, user);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`InputOTPSlot`].
#[derive(Clone, PartialEq, Props)]
pub struct InputOTPSlotProps {
    #[props(default, into)]
    pub id: Option<String>,
    pub index: usize,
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
}

/// Individual OTP character slot wrapping `monoxus::pin_input::PinInputCell`.
#[component]
pub fn InputOTPSlot(props: InputOTPSlotProps) -> Element {
    let ctx = monoxus::pin_input::use_pin_input_context();
    let cell_data = ctx.runtime.cell_data(props.index);
    let display_char = ctx.runtime.display_char_for_cell(&cell_data);
    let is_invalid = (ctx.runtime.invalid)();

    let merged_class = crate::utils::cn2(INPUT_OTP_SLOT_BASE_CLASS, props.class.as_deref());

    let mut slot_attrs = Vec::with_capacity(3);
    slot_attrs.push(Attribute::new("data-slot", "input-otp-slot", None, false));
    slot_attrs.push(Attribute::new(
        "data-active",
        if cell_data.is_active { "true" } else { "false" },
        None,
        false,
    ));
    if is_invalid {
        slot_attrs.push(Attribute::new("aria-invalid", "true", None, false));
    }
    let attributes = merge_props(slot_attrs, props.attributes);

    let slot_children = rsx! {
        if let Some(ch) = display_char {
            "{ch}"
        }
        if cell_data.has_fake_caret {
            div {
                class: INPUT_OTP_CARET_CLASS,
                div {
                    class: INPUT_OTP_CARET_LINE_CLASS,
                }
            }
        }
    };

    rsx! {
        monoxus::pin_input::PinInputCell {
            id: props.id,
            index: props.index,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            children: Some(slot_children),
        }
    }
}

/// Properties for [`InputOTPSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct InputOTPSeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual separator between [`InputOTPGroup`] segments.
#[component]
pub fn InputOTPSeparator(props: InputOTPSeparatorProps) -> Element {
    let merged_class = crate::utils::cn2(INPUT_OTP_SEPARATOR_BASE_CLASS, props.class.as_deref());

    let mut base = Vec::with_capacity(3);
    if let Some(id) = props.id {
        base.push(Attribute::new("id", id, None, false));
    }
    base.push(Attribute::new(
        "data-slot",
        "input-otp-separator",
        None,
        false,
    ));
    base.push(Attribute::new("role", "separator", None, false));
    let user = collect_user_attrs(Some(merged_class), props.style, props.attributes);
    let merged = merge_props(base, user);

    rsx! {
        div {
            ..merged,
            Minus {}
        }
    }
}

pub use self::{
    InputOTP as Root,
    InputOTPProps as RootProps,
    InputOTPGroup as Group,
    InputOTPGroupProps as GroupProps,
    InputOTPSlot as Slot,
    InputOTPSlotProps as SlotProps,
    InputOTPSeparator as Separator,
    InputOTPSeparatorProps as SeparatorProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_otp_renders_slots_with_data_active_and_invalid_attrs() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    InputOTP {
                        max_length: 4,
                        default_value: "12",
                        invalid: Some(true),
                        InputOTPGroup {
                            InputOTPSlot {
                                index: 0,
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    let mut out = captured.borrow_mut();
                                    for attr in &attrs {
                                        if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                            out.push((attr.name.to_string(), val.clone()));
                                        }
                                    }
                                    rsx! { div { ..attrs } }
                                }),
                            }
                            InputOTPSlot { index: 1 }
                        }
                        InputOTPSeparator {}
                        InputOTPGroup {
                            InputOTPSlot { index: 2 }
                            InputOTPSlot { index: 3 }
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
                .any(|(k, v)| k == "data-slot" && v == "input-otp-slot"),
            "expected data-slot=input-otp-slot, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-active" && v == "false"),
            "expected data-active=false when unfocused, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "aria-invalid" && v == "true"),
            "expected aria-invalid=true when invalid, got: {attrs:?}"
        );
        let slot_class = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let slot_tokens: Vec<&str> = slot_class.split_whitespace().collect();
        assert!(
            slot_tokens.contains(&"pointer-events-none"),
            "expected pointer-events-none on InputOTPSlot so clicks reach overlaid <input>, got: {slot_class}"
        );
        assert!(
            slot_tokens.contains(&"data-[active=true]:z-10"),
            "expected data-[active=true]:z-10 on InputOTPSlot, got: {slot_class}"
        );
    }

    #[test]
    fn input_otp_forwards_input_class_to_inner_input_and_container_class_to_root() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                InputOTP {
                    max_length: 4,
                    class: "custom-otp-input",
                    container_class: "custom-otp-container",
                    InputOTPGroup {
                        InputOTPSlot { index: 0 }
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let class_attrs: Vec<String> = mutations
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
            .collect();

        assert!(
            class_attrs.iter().any(|c| {
                let toks: Vec<&str> = c.split_whitespace().collect();
                toks.contains(&"disabled:cursor-not-allowed")
                    && toks.contains(&"custom-otp-input")
                    && !toks.contains(&"custom-otp-container")
            }),
            "expected disabled:cursor-not-allowed + custom-otp-input on <input>, got: {class_attrs:?}"
        );
        assert!(
            class_attrs.iter().any(|c| {
                let toks: Vec<&str> = c.split_whitespace().collect();
                toks.contains(&"custom-otp-container") && !toks.contains(&"custom-otp-input")
            }),
            "expected custom-otp-container on root container, got: {class_attrs:?}"
        );
    }
}
