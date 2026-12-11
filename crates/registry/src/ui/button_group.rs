#![forbid(unsafe_code)]

//! Button group component family (`ButtonGroup`, `ButtonGroupText`, `ButtonGroupSeparator`,
//! `ButtonGroupOrientation`, `button_group_variants`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::utils::cn;

const BUTTON_GROUP_BASE_CLASS: &str = "cn-button-group group/button-group flex w-fit items-stretch *:focus-visible:relative *:focus-visible:z-10 [&>[data-slot=select-trigger]:not([class*='w-'])]:w-fit [&>input]:flex-1";
const BUTTON_GROUP_TEXT_BASE_CLASS: &str =
    "cn-button-group-text flex items-center [&_svg]:pointer-events-none";
const BUTTON_GROUP_SEPARATOR_BASE_CLASS: &str = "cn-button-group-separator relative self-stretch data-horizontal:mx-px data-horizontal:w-auto data-vertical:my-px data-vertical:h-auto";

/// Layout orientation for [`ButtonGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl ButtonGroupOrientation {
    /// Returns the canonical `data-orientation` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    /// Returns the orientation classes for this button group.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Horizontal => {
                "cn-button-group-orientation-horizontal [&>*:not(:first-child)]:rounded-s-none [&>*:not(:first-child)]:border-s-0 [&>*:not(:last-child)]:rounded-e-none"
            }
            Self::Vertical => {
                "cn-button-group-orientation-vertical flex-col [&>*:not(:first-child)]:rounded-t-none [&>*:not(:first-child)]:border-t-0 [&>*:not(:last-child)]:rounded-b-none"
            }
        }
    }
}

/// Computes the merged Tailwind class list for [`ButtonGroup`].
#[must_use]
pub fn button_group_variants(orientation: ButtonGroupOrientation, class: Option<&str>) -> String {
    cn([
        BUTTON_GROUP_BASE_CLASS,
        orientation.cn_class(),
        class.unwrap_or_default(),
    ])
}

fn button_group_class(
    orientation: ButtonGroupOrientation,
    nested: bool,
    class: Option<&str>,
) -> String {
    let base = button_group_variants(orientation, None);
    cn([
        base.as_str(),
        if nested { "gap-2" } else { "" },
        class.unwrap_or_default(),
    ])
}

fn button_group_text_class(outlined: bool, class: Option<&str>) -> String {
    cn([
        BUTTON_GROUP_TEXT_BASE_CLASS,
        if outlined { "border bg-muted" } else { "" },
        class.unwrap_or_default(),
    ])
}

/// Properties for [`ButtonGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct ButtonGroupProps {
    /// Layout direction (`Horizontal` or `Vertical`).
    #[props(default)]
    pub orientation: ButtonGroupOrientation,
    /// Blitz `has-[>[data-slot=button-group]]` mitigation: applies `gap-2` when nesting groups.
    #[props(default = false)]
    pub nested: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button group contents.
    #[props(default)]
    pub children: Element,
}

/// Groups related buttons or controls with joined borders and corners.
#[component]
pub fn ButtonGroup(props: ButtonGroupProps) -> Element {
    let merged_class = button_group_class(props.orientation, props.nested, props.class.as_deref());
    let base = vec![
        Attribute::new("role", "group", None, false),
        Attribute::new("data-slot", "button-group", None, false),
        Attribute::new("data-orientation", props.orientation.as_str(), None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ButtonGroupText`].
#[derive(Clone, PartialEq, Props)]
pub struct ButtonGroupTextProps {
    /// Blitz fallback applying explicit `border bg-muted` styling.
    #[props(default = false)]
    pub outlined: bool,
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<div>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Text or icon contents.
    #[props(default)]
    pub children: Element,
}

/// Text or label segment styled to align seamlessly inside a [`ButtonGroup`].
#[component]
pub fn ButtonGroupText(props: ButtonGroupTextProps) -> Element {
    let merged_class = button_group_text_class(props.outlined, props.class.as_deref());
    let base = vec![
        Attribute::new("data-slot", "button-group-text", None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ButtonGroupSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct ButtonGroupSeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = SeparatorOrientation::Vertical)]
    pub orientation: SeparatorOrientation,
    #[props(default = true)]
    pub decorative: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual divider between controls inside a [`ButtonGroup`], defaulting to vertical orientation.
#[component]
pub fn ButtonGroupSeparator(props: ButtonGroupSeparatorProps) -> Element {
    let merged_class = cn([
        BUTTON_GROUP_SEPARATOR_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "button-group-separator",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        Separator {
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
    fn button_group_orientation_and_variants() {
        assert_eq!(
            ButtonGroupOrientation::default(),
            ButtonGroupOrientation::Horizontal
        );
        assert_eq!(ButtonGroupOrientation::Horizontal.as_str(), "horizontal");
        assert_eq!(ButtonGroupOrientation::Vertical.as_str(), "vertical");

        let vertical =
            button_group_variants(ButtonGroupOrientation::Vertical, Some("tracking-wide"));
        let tokens: Vec<&str> = vertical.split_whitespace().collect();
        assert!(tokens.contains(&"flex"), "got: {vertical}");
        assert!(tokens.contains(&"flex-col"), "got: {vertical}");
        assert!(tokens.contains(&"tracking-wide"), "got: {vertical}");

        let nested = button_group_class(ButtonGroupOrientation::Horizontal, true, None);
        assert!(
            nested.split_whitespace().any(|t| t == "gap-2"),
            "got: {nested}"
        );

        let outlined = button_group_text_class(true, None);
        let outlined_tokens: Vec<&str> = outlined.split_whitespace().collect();
        assert!(outlined_tokens.contains(&"border"), "got: {outlined}");
        assert!(outlined_tokens.contains(&"bg-muted"), "got: {outlined}");
    }

    #[test]
    fn button_group_separator_defaults_to_vertical() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    ButtonGroupSeparator {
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
            attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "button-group-separator"),
            "expected data-slot=button-group-separator, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-orientation" && v == "vertical"),
            "expected data-orientation=vertical, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let class_tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            class_tokens.contains(&"cn-button-group-separator"),
            "expected button group separator marker in: {class_val}"
        );
        assert!(
            class_tokens.contains(&"cn-separator"),
            "expected separator base marker in: {class_val}"
        );
        assert!(
            !class_tokens.contains(&"bg-border"),
            "Separator must not emit utility bg-border that overrides button-group separator style: {class_val}"
        );
    }

    #[test]
    fn button_group_separator_allows_caller_bg_override() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<String>>| {
                rsx! {
                    ButtonGroupSeparator {
                        class: "bg-primary",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            for attr in &attrs {
                                if attr.name == "class"
                                    && let dioxus::core::AttributeValue::Text(val) = &attr.value
                                {
                                    *captured.borrow_mut() = val.clone();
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

        let class_val = captured.borrow();
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(tokens.contains(&"bg-primary"), "got: {class_val}");
        assert!(
            tokens.contains(&"cn-button-group-separator"),
            "got: {class_val}"
        );
        assert!(!tokens.contains(&"bg-border"), "got: {class_val}");
    }
}
