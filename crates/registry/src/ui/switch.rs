//! Switch component wrapping `monoxus::switch::SwitchRoot` and
//! `monoxus::switch::SwitchThumb`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

const SWITCH_BASE_CLASS: &str = "cn-switch peer group/switch relative inline-flex items-center transition-all outline-none after:absolute after:-inset-x-3 after:-inset-y-2 data-disabled:cursor-not-allowed data-disabled:opacity-50";
const SWITCH_THUMB_CLASS: &str =
    "cn-switch-thumb pointer-events-none block ring-0 transition-transform";

pub use shadcn_core::variants::SwitchSize;

/// Properties for [`Switch`].
#[derive(Clone, PartialEq, Props)]
pub struct SwitchProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub size: SwitchSize,
    #[props(default)]
    pub checked: Option<bool>,
    #[props(default = false)]
    pub default_checked: bool,
    #[props(default)]
    pub on_checked_change: Option<EventHandler<bool>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default = String::from("on"), into)]
    pub value: String,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Styled toggle switch wrapping `monoxus::switch::SwitchRoot`.
#[component]
pub fn Switch(props: SwitchProps) -> Element {
    let merged_class = crate::utils::cn2(SWITCH_BASE_CLASS, props.class.as_deref());
    let thumb_class = crate::utils::cn2(SWITCH_THUMB_CLASS, None);
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "switch", None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::switch::SwitchRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            checked: props.checked,
            default_checked: props.default_checked,
            on_checked_change: props.on_checked_change,
            disabled: props.disabled,
            required: props.required,
            read_only: props.read_only,
            invalid: props.invalid,
            aria_describedby: props.aria_describedby,
            name: props.name,
            value: props.value,
            form: props.form,
            child: props.child,
            attributes: attributes,
            monoxus::switch::SwitchThumb {
                class: thumb_class,
                attributes: vec![
                    Attribute::new("data-slot", "switch-thumb", None, false),
                    Attribute::new("data-size", props.size.as_str(), None, false),
                ],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_size_as_str_values() {
        assert_eq!(SwitchSize::default(), SwitchSize::Default);
        assert_eq!(SwitchSize::Default.as_str(), "default");
        assert_eq!(SwitchSize::Sm.as_str(), "sm");
    }

    #[test]
    fn switch_emits_data_slot_size_and_group_class_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Switch {
                        size: SwitchSize::Sm,
                        default_checked: true,
                        class: "tracking-wide",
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
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs.iter().any(|(k, v)| k == "data-slot" && v == "switch"),
            "expected data-slot=switch, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "data-size" && v == "sm"),
            "expected data-size=sm, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "switch"),
            "expected role=switch, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"group/switch"),
            "missing `group/switch` in: {class_val}"
        );
        assert!(
            tokens.contains(&"inline-flex"),
            "missing `inline-flex` in: {class_val}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing custom token `tracking-wide` in: {class_val}"
        );
    }

    #[test]
    fn switch_default_mounts_with_thumb_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Switch { default_checked: true }
            }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn switch_thumb_emits_data_size_matching_switch_size() {
        for (size, expected) in [(SwitchSize::Default, "default"), (SwitchSize::Sm, "sm")] {
            let mut dom = VirtualDom::new_with_props(
                |sz: SwitchSize| {
                    rsx! {
                        Switch { size: sz, default_checked: true }
                    }
                },
                size,
            );
            let mut mutations = dioxus::core::Mutations::default();
            dom.rebuild(&mut mutations);
            let size_attrs: Vec<&str> = mutations
                .edits
                .iter()
                .filter_map(|m| match m {
                    dioxus::core::Mutation::SetAttribute {
                        name,
                        value: dioxus::core::AttributeValue::Text(val),
                        ..
                    } if *name == "data-size" => Some(val.as_str()),
                    _ => None,
                })
                .collect();
            assert!(
                size_attrs.len() >= 2 && size_attrs.iter().all(|v| *v == expected),
                "expected both SwitchRoot and SwitchThumb to emit data-size={expected}, got: {size_attrs:?}"
            );
        }
    }
}
