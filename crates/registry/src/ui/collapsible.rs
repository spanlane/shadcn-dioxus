//! Collapsible disclosure components wrapping `monoxus::collapsible`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

/// Properties for [`Collapsible`].
#[derive(Clone, PartialEq, Props)]
pub struct CollapsibleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Interactive container expanding and collapsing a panel, wrapping `monoxus::collapsible::CollapsibleRoot`.
#[component]
pub fn Collapsible(props: CollapsibleProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "collapsible", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::collapsible::CollapsibleRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            open: props.open,
            default_open: props.default_open,
            disabled: props.disabled,
            on_open_change: props.on_open_change,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CollapsibleTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct CollapsibleTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub aria_controls: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Button that toggles the enclosing [`Collapsible`].
#[component]
pub fn CollapsibleTrigger(props: CollapsibleTriggerProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "collapsible-trigger",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::collapsible::CollapsibleTrigger {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            aria_controls: props.aria_controls,
            on_click: props.on_click,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CollapsibleContent`].
#[derive(Clone, PartialEq, Props)]
pub struct CollapsibleContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub hidden_until_found: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Expandable content region inside [`Collapsible`].
#[component]
pub fn CollapsibleContent(props: CollapsibleContentProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "collapsible-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::collapsible::CollapsibleContent {
            id: props.id,
            class: merged_class,
            style: props.style,
            force_mount: props.force_mount,
            hidden_until_found: props.hidden_until_found,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

pub use self::{
    Collapsible as Root,
    CollapsibleProps as RootProps,
    CollapsibleTrigger as Trigger,
    CollapsibleTriggerProps as TriggerProps,
    CollapsibleContent as Content,
    CollapsibleContentProps as ContentProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsible_mounts_and_emits_data_slots() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Collapsible {
                        default_open: true,
                        CollapsibleTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let mut out = captured.borrow_mut();
                                for attr in &attrs {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! { button { ..attrs } }
                            }),
                            "Toggle"
                        }
                        CollapsibleContent { "Details" }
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
                .any(|(k, v)| k == "data-slot" && v == "collapsible-trigger"),
            "expected data-slot=collapsible-trigger, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "data-state" && v == "open"),
            "expected data-state=open when default_open=true, got: {attrs:?}"
        );
    }
}
