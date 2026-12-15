//! RadioGroup and RadioGroupItem components wrapping `monoxus::radio_group`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::radio_group::RadioGroupOrientation;

const RADIO_GROUP_BASE_CLASS: &str = "cn-radio-group w-full";
const RADIO_GROUP_ITEM_BASE_CLASS: &str = "cn-radio-group-item group/radio-group-item peer relative aspect-square shrink-0 border outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed disabled:opacity-50";
const RADIO_GROUP_INDICATOR_CLASS: &str = "cn-radio-group-indicator";
const RADIO_GROUP_INDICATOR_ICON_CLASS: &str = "cn-radio-group-indicator-icon";

/// Properties for [`RadioGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct RadioGroupProps {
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
    #[props(default)]
    pub orientation: Option<RadioGroupOrientation>,
    #[props(default)]
    pub dir: Option<monoxus::foundation::shared::Direction>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Styled radio group container wrapping `monoxus::radio_group::RadioGroupRoot`.
#[component]
pub fn RadioGroup(props: RadioGroupProps) -> Element {
    let merged_class = crate::utils::cn2(RADIO_GROUP_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "radio-group", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::radio_group::RadioGroupRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            disabled: props.disabled,
            required: props.required,
            read_only: props.read_only,
            invalid: props.invalid,
            aria_describedby: props.aria_describedby,
            orientation: props.orientation,
            dir: props.dir,
            loop_focus: props.loop_focus,
            name: props.name,
            form: props.form,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`RadioGroupItem`].
#[derive(Clone, PartialEq, Props)]
pub struct RadioGroupItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Styled radio item wrapping `monoxus::radio_group::RadioGroupItem`.
///
/// Propagates `aria-invalid="true"` onto the item when the enclosing
/// [`RadioGroup`] is marked invalid.
#[component]
pub fn RadioGroupItem(props: RadioGroupItemProps) -> Element {
    let merged_class = crate::utils::cn2(RADIO_GROUP_ITEM_BASE_CLASS, props.class.as_deref());
    let indicator_class = crate::utils::cn2(RADIO_GROUP_INDICATOR_CLASS, None);
    let indicator_icon_class = crate::utils::cn2(RADIO_GROUP_INDICATOR_ICON_CLASS, None);

    let mut slot_attrs = Vec::with_capacity(2);
    slot_attrs.push(Attribute::new("data-slot", "radio-group-item", None, false));
    if monoxus::radio_group::try_use_radio_group_context()
        .is_some_and(|ctx| ctx.runtime.is_invalid())
    {
        slot_attrs.push(Attribute::new("aria-invalid", "true", None, false));
    }
    let attributes = merge_props(slot_attrs, props.attributes);

    rsx! {
        monoxus::radio_group::RadioGroupItem {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            disabled: props.disabled,
            child: props.child,
            attributes: attributes,
            monoxus::radio_group::RadioGroupIndicator {
                class: indicator_class,
                attributes: vec![Attribute::new(
                    "data-slot",
                    "radio-group-indicator",
                    None,
                    false,
                )],
                span { class: "{indicator_icon_class}" }
            }
        }
    }
}

pub use self::{
    RadioGroup as Root,
    RadioGroupProps as RootProps,
    RadioGroupItem as Item,
    RadioGroupItemProps as ItemProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radio_group_item_propagates_aria_invalid_when_group_invalid() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    RadioGroup {
                        default_value: "a",
                        invalid: Some(true),
                        RadioGroupItem {
                            value: "a",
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
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "radio-group-item"),
            "expected data-slot=radio-group-item, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "aria-invalid" && v == "true"),
            "expected aria-invalid=true when group is invalid, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"aspect-square"),
            "missing `aspect-square` in: {class_val}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing custom token `tracking-wide` in: {class_val}"
        );
    }

    #[test]
    fn radio_group_mounts_default_items_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                RadioGroup {
                    default_value: "comfortable",
                    RadioGroupItem { value: "default" }
                    RadioGroupItem { value: "comfortable" }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
