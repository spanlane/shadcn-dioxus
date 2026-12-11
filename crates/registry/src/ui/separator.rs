//! Separator component wrapping `monoxus::Separator`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::separator::SeparatorOrientation;

const SEPARATOR_BASE_CLASS: &str = "cn-separator shrink-0 data-horizontal:h-px data-horizontal:w-full data-vertical:w-px data-vertical:self-stretch";

/// Properties for [`Separator`].
#[derive(Clone, PartialEq, Props)]
pub struct SeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub orientation: SeparatorOrientation,
    #[props(default = true)]
    pub decorative: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual or semantic divider component wrapping `monoxus::Separator`.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    let merged_class = crate::utils::cn2(SEPARATOR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "separator", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::Separator {
            id: props.id,
            class: merged_class,
            style: props.style,
            orientation: props.orientation,
            decorative: props.decorative,
            child: props.child,
            attributes: attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separator_props_default_decorative_is_true() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Separator {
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
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "none"),
            "expected default decorative Separator to emit role=none, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "separator"),
            "expected data-slot=separator, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-orientation" && v == "horizontal"),
            "expected data-orientation=horizontal, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"cn-separator"),
            "expected separator style class in: {class_val}"
        );
        assert!(
            !tokens.contains(&"bg-border"),
            "Separator must rely on @layer base style so button-group separator wins: {class_val}"
        );
    }
}
