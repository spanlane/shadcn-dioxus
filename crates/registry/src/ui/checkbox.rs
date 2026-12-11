//! Checkbox component wrapping `monoxus::checkbox::CheckboxRoot` and
//! `monoxus::checkbox::CheckboxIndicator`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::checkbox::CheckedState;

const CHECKBOX_BASE_CLASS: &str = "cn-checkbox peer relative shrink-0 outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed disabled:opacity-50";
const CHECKBOX_INDICATOR_CLASS: &str =
    "cn-checkbox-indicator grid place-content-center text-current transition-none";

/// Properties for [`Checkbox`].
#[derive(Clone, PartialEq, Props)]
pub struct CheckboxProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub checked: Option<CheckedState>,
    #[props(default, into)]
    pub default_checked: CheckedState,
    #[props(default)]
    pub on_checked_change: Option<EventHandler<CheckedState>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default = String::from("on"), into)]
    pub value: String,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
fn CheckboxIndicatorIcon() -> Element {
    match monoxus::checkbox::use_checkbox_context().checked_state() {
        CheckedState::Indeterminate => rsx! { crate::icons::Minus {} },
        CheckedState::Checked => rsx! { crate::icons::Check {} },
        CheckedState::Unchecked => rsx! {},
    }
}

/// Styled checkbox control wrapping `monoxus::checkbox::CheckboxRoot`.
#[component]
pub fn Checkbox(props: CheckboxProps) -> Element {
    let merged_class = crate::utils::cn2(CHECKBOX_BASE_CLASS, props.class.as_deref());
    let indicator_class = crate::utils::cn2(CHECKBOX_INDICATOR_CLASS, None);
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "checkbox", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::checkbox::CheckboxRoot {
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
            name: props.name,
            value: props.value,
            form: props.form,
            aria_describedby: props.aria_describedby,
            child: props.child,
            attributes: attributes,
            monoxus::checkbox::CheckboxIndicator {
                class: indicator_class,
                attributes: vec![Attribute::new(
                    "data-slot",
                    "checkbox-indicator",
                    None,
                    false,
                )],
                CheckboxIndicatorIcon {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkbox_emits_data_slot_and_role_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Checkbox {
                        default_checked: CheckedState::Checked,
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
            attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "checkbox"),
            "expected data-slot=checkbox, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "checkbox"),
            "expected role=checkbox, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "aria-checked" && v == "true"),
            "expected aria-checked=true, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(tokens.contains(&"peer"), "missing `peer` in: {class_val}");
        assert!(
            tokens.contains(&"shrink-0"),
            "missing `shrink-0` in: {class_val}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing custom token `tracking-wide` in: {class_val}"
        );
    }

    #[test]
    fn checkbox_default_mounts_with_indicator_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Checkbox { default_checked: CheckedState::Checked }
            }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn checkbox_indeterminate_renders_minus_icon_and_checked_renders_check_icon() {
        fn has_svg_path(mutations: &dioxus::core::Mutations, d_value: &str) -> bool {
            mutations.edits.iter().any(|edit| {
                matches!(
                    edit,
                    dioxus::core::Mutation::SetAttribute {
                        name,
                        value: dioxus::core::AttributeValue::Text(val),
                        ..
                    } if name == "d" && val == d_value
                )
            })
        }

        let mut dom_indet = VirtualDom::new(|| {
            rsx! {
                Checkbox { default_checked: CheckedState::Indeterminate }
            }
        });
        let mut muts_indet = dioxus::core::Mutations::default();
        dom_indet.rebuild(&mut muts_indet);
        assert!(
            has_svg_path(&muts_indet, "M5 12h14"),
            "expected Minus icon path in indeterminate Checkbox"
        );
        assert!(
            !has_svg_path(&muts_indet, "M20 6 9 17l-5-5"),
            "did not expect Check icon path in indeterminate Checkbox"
        );
        assert!(
            muts_indet.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-state" && val == "indeterminate"
            )),
            "expected data-state=indeterminate attribute"
        );

        let mut dom_checked = VirtualDom::new(|| {
            rsx! {
                Checkbox { default_checked: CheckedState::Checked }
            }
        });
        let mut muts_checked = dioxus::core::Mutations::default();
        dom_checked.rebuild(&mut muts_checked);
        assert!(
            has_svg_path(&muts_checked, "M20 6 9 17l-5-5"),
            "expected Check icon path in checked Checkbox"
        );
        assert!(
            !has_svg_path(&muts_checked, "M5 12h14"),
            "did not expect Minus icon path in checked Checkbox"
        );
    }
}
