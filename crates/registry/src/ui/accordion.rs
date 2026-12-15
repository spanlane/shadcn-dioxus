//! Accordion components wrapping `monoxus::accordion`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::icons::{ChevronDown, ChevronUp};

pub use monoxus::accordion::{AccordionDirection, AccordionMode, AccordionOrientation};

const ACCORDION_BASE_CLASS: &str = "cn-accordion flex w-full flex-col";
const ACCORDION_ITEM_BASE_CLASS: &str = "cn-accordion-item";
const ACCORDION_TRIGGER_BASE_CLASS: &str = "cn-accordion-trigger group/accordion-trigger relative flex flex-1 items-start justify-between border border-transparent transition-all outline-none disabled:pointer-events-none disabled:opacity-50";
const ACCORDION_TRIGGER_DOWN_ICON_CLASS: &str = "cn-accordion-trigger-icon pointer-events-none shrink-0 group-aria-expanded/accordion-trigger:hidden";
const ACCORDION_TRIGGER_UP_ICON_CLASS: &str = "cn-accordion-trigger-icon pointer-events-none hidden shrink-0 group-aria-expanded/accordion-trigger:inline";
const ACCORDION_CONTENT_BASE_CLASS: &str = "cn-accordion-content overflow-hidden";
const ACCORDION_CONTENT_INNER_BASE_CLASS: &str = "cn-accordion-content-inner [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground [&_p:not(:last-child)]:mb-4";

/// Properties for [`Accordion`].
#[derive(Clone, PartialEq, Props)]
pub struct AccordionProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub mode: AccordionMode,
    #[props(default)]
    pub orientation: AccordionOrientation,
    #[props(default)]
    pub dir: Option<AccordionDirection>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub values: Option<Vec<String>>,
    #[props(default)]
    pub default_values: Option<Vec<String>>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<String>>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Vertically stacked interactive disclosure headings wrapping `monoxus::accordion::AccordionRoot`.
#[component]
pub fn Accordion(props: AccordionProps) -> Element {
    let merged_class = crate::utils::cn2(ACCORDION_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "accordion", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::accordion::AccordionRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            mode: props.mode,
            orientation: props.orientation,
            dir: props.dir,
            loop_focus: props.loop_focus,
            disabled: props.disabled,
            value: props.value,
            default_value: props.default_value,
            values: props.values,
            default_values: props.default_values,
            on_value_change: props.on_value_change,
            on_values_change: props.on_values_change,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`AccordionItem`].
#[derive(Clone, PartialEq, Props)]
pub struct AccordionItemProps {
    #[props(into)]
    pub value: String,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Single collapsible section inside [`Accordion`].
#[component]
pub fn AccordionItem(props: AccordionItemProps) -> Element {
    let merged_class = crate::utils::cn2(ACCORDION_ITEM_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "accordion-item", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::accordion::AccordionItem {
            value: props.value,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`AccordionTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct AccordionTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = 3)]
    pub level: u8,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Heading and trigger button toggling an [`AccordionItem`].
#[component]
pub fn AccordionTrigger(props: AccordionTriggerProps) -> Element {
    let merged_class = crate::utils::cn2(ACCORDION_TRIGGER_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "accordion-trigger",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::accordion::AccordionHeader {
            level: props.level,
            class: "flex",
            monoxus::accordion::AccordionTrigger {
                id: props.id,
                class: merged_class,
                style: props.style,
                on_click: props.on_click,
                on_key_down: props.on_key_down,
                on_mounted: props.on_mounted,
                child: props.child,
                attributes: attributes,
                {props.children}
                ChevronDown {
                    class: ACCORDION_TRIGGER_DOWN_ICON_CLASS,
                    "data-slot": "accordion-trigger-icon",
                }
                ChevronUp {
                    class: ACCORDION_TRIGGER_UP_ICON_CLASS,
                    "data-slot": "accordion-trigger-icon",
                }
            }
        }
    }
}

/// Properties for [`AccordionContent`].
#[derive(Clone, PartialEq, Props)]
pub struct AccordionContentProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Expandable content panel inside an [`AccordionItem`].
#[component]
pub fn AccordionContent(props: AccordionContentProps) -> Element {
    let outer_class = crate::utils::cn([ACCORDION_CONTENT_BASE_CLASS]);
    let inner_class = crate::utils::cn2(ACCORDION_CONTENT_INNER_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "accordion-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::accordion::AccordionContent {
            class: outer_class,
            style: props.style,
            force_mount: props.force_mount,
            child: props.child,
            attributes: attributes,
            div {
                class: "{inner_class}",
                {props.children}
            }
        }
    }
}

pub use self::{
    Accordion as Root,
    AccordionProps as RootProps,
    AccordionItem as Item,
    AccordionItemProps as ItemProps,
    AccordionTrigger as Trigger,
    AccordionTriggerProps as TriggerProps,
    AccordionContent as Content,
    AccordionContentProps as ContentProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accordion_mounts_and_emits_data_slots() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Accordion {
                        default_value: "item-1",
                        AccordionItem {
                            value: "item-1",
                            AccordionTrigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    let mut out = captured.borrow_mut();
                                    for attr in &attrs {
                                        if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                            out.push((attr.name.to_string(), val.clone()));
                                        }
                                    }
                                    rsx! { button { ..attrs } }
                                }),
                                "Section 1"
                            }
                            AccordionContent { "Panel 1" }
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
                .any(|(k, v)| k == "data-slot" && v == "accordion-trigger"),
            "expected data-slot=accordion-trigger, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "data-state" && v == "open"),
            "expected data-state=open for default_value item, got: {attrs:?}"
        );
    }
}
