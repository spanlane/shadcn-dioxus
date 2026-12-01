//! Aspect ratio container wrapping `monoxus::AspectRatio`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

/// Properties for [`AspectRatio`].
#[derive(Clone, PartialEq, Props)]
pub struct AspectRatioProps {
    #[props(default = 1.0)]
    pub ratio: f64,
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

/// Displays content within a desired aspect ratio.
#[component]
pub fn AspectRatio(props: AspectRatioProps) -> Element {
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "aspect-ratio", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::AspectRatio {
            ratio: props.ratio,
            id: props.id,
            class: props.class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}
