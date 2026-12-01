//! Label component wrapping `monoxus::Label`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

const LABEL_BASE_CLASS: &str =
    "cn-label flex items-center select-none group-data-disabled:pointer-events-none peer-disabled:cursor-not-allowed";

/// Properties for [`Label`].
#[derive(Clone, PartialEq, Props)]
pub struct LabelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub r#for: Option<String>,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default)]
    pub disabled: Option<bool>,
    #[props(default)]
    pub required: Option<bool>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Accessible form label component wrapping `monoxus::Label`.
#[component]
pub fn Label(props: LabelProps) -> Element {
    let merged_class = crate::utils::cn2(LABEL_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "label", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::Label {
            id: props.id,
            class: merged_class,
            style: props.style,
            r#for: props.r#for,
            invalid: props.invalid,
            disabled: props.disabled,
            required: props.required,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}
