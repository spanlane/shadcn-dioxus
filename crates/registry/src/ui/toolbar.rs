//! Toolbar component family wrapping `monoxus::toolbar`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub type ToolbarOrientation = monoxus::foundation::shared::Orientation;
pub type ToolbarDirection = monoxus::foundation::shared::Direction;
pub use monoxus::toolbar::ToolbarToggleGroupMode;

const TOOLBAR_BASE_CLASS: &str = "cn-toolbar flex w-fit items-center data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch";
const TOOLBAR_BUTTON_BASE_CLASS: &str = "cn-toolbar-button inline-flex items-center justify-center whitespace-nowrap outline-none disabled:pointer-events-none disabled:opacity-50 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";
const TOOLBAR_LINK_BASE_CLASS: &str = "cn-toolbar-link inline-flex items-center justify-center whitespace-nowrap outline-none [&_svg]:pointer-events-none [&_svg]:shrink-0";
const TOOLBAR_SEPARATOR_BASE_CLASS: &str = "cn-toolbar-separator shrink-0";
const TOOLBAR_TOGGLE_GROUP_BASE_CLASS: &str = "cn-toolbar-toggle-group inline-flex items-center data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch";
const TOOLBAR_TOGGLE_ITEM_BASE_CLASS: &str = "cn-toolbar-toggle-item inline-flex items-center justify-center whitespace-nowrap outline-none disabled:pointer-events-none disabled:opacity-50 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";

/// Properties for [`Toolbar`].
#[derive(Clone, PartialEq, Props)]
pub struct ToolbarProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ToolbarOrientation::Horizontal)]
    pub orientation: ToolbarOrientation,
    #[props(default)]
    pub dir: Option<ToolbarDirection>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Accessible container for grouping action buttons, links, separators, and toggle groups.
#[component]
pub fn Toolbar(props: ToolbarProps) -> Element {
    let merged_class = crate::utils::cn2(TOOLBAR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "toolbar", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::toolbar::ToolbarRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            orientation: props.orientation,
            dir: props.dir,
            loop_focus: props.loop_focus,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ToolbarButton`].
#[derive(Clone, PartialEq, Props)]
pub struct ToolbarButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub value: Option<String>,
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

/// Action button participating in [`Toolbar`] roving keyboard focus.
#[component]
pub fn ToolbarButton(props: ToolbarButtonProps) -> Element {
    let merged_class = crate::utils::cn2(TOOLBAR_BUTTON_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "toolbar-button", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::toolbar::ToolbarButton {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            value: props.value,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ToolbarLink`].
#[derive(Clone, PartialEq, Props)]
pub struct ToolbarLinkProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub target: Option<String>,
    #[props(default, into)]
    pub rel: Option<String>,
    #[props(default, into)]
    pub download: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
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

/// Navigation link participating in [`Toolbar`] roving keyboard focus.
#[component]
pub fn ToolbarLink(props: ToolbarLinkProps) -> Element {
    let merged_class = crate::utils::cn2(TOOLBAR_LINK_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "toolbar-link", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::toolbar::ToolbarLink {
            id: props.id,
            class: merged_class,
            style: props.style,
            href: props.href,
            target: props.target,
            rel: props.rel,
            download: props.download,
            value: props.value,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ToolbarSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct ToolbarSeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub decorative: bool,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual or semantic divider separating groups of items within [`Toolbar`].
#[component]
pub fn ToolbarSeparator(props: ToolbarSeparatorProps) -> Element {
    let merged_class = crate::utils::cn2(TOOLBAR_SEPARATOR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "toolbar-separator",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::toolbar::ToolbarSeparator {
            id: props.id,
            class: merged_class,
            style: props.style,
            decorative: props.decorative,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`ToolbarToggleGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct ToolbarToggleGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub r#type: ToolbarToggleGroupMode,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub values: Option<Vec<String>>,
    #[props(default)]
    pub default_values: Option<Vec<String>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<String>>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub role: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Single- or multi-select toggle group embedded within [`Toolbar`].
#[component]
pub fn ToolbarToggleGroup(props: ToolbarToggleGroupProps) -> Element {
    let merged_class = crate::utils::cn2(TOOLBAR_TOGGLE_GROUP_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "toolbar-toggle-group",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::toolbar::ToolbarToggleGroup {
            id: props.id,
            class: merged_class,
            style: props.style,
            r#type: props.r#type,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            values: props.values,
            default_values: props.default_values,
            on_values_change: props.on_values_change,
            disabled: props.disabled,
            role: props.role,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ToolbarToggleItem`].
#[derive(Clone, PartialEq, Props)]
pub struct ToolbarToggleItemProps {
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

/// Toggleable item inside a [`ToolbarToggleGroup`].
#[component]
pub fn ToolbarToggleItem(props: ToolbarToggleItemProps) -> Element {
    let merged_class = crate::utils::cn2(TOOLBAR_TOGGLE_ITEM_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "toolbar-toggle-item",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::toolbar::ToolbarToggleItem {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            disabled: props.disabled,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

pub use self::{
    Toolbar as Root,
    ToolbarProps as RootProps,
    ToolbarButton as Button,
    ToolbarButtonProps as ButtonProps,
    ToolbarLink as Link,
    ToolbarLinkProps as LinkProps,
    ToolbarSeparator as Separator,
    ToolbarSeparatorProps as SeparatorProps,
    ToolbarToggleGroup as ToggleGroup,
    ToolbarToggleGroupProps as ToggleGroupProps,
    ToolbarToggleItem as ToggleItem,
    ToolbarToggleItemProps as ToggleItemProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolbar_emits_data_slot_and_role_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Toolbar {
                        class: "tracking-wide",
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
                .any(|(k, v)| k == "data-slot" && v == "toolbar"),
            "expected data-slot=toolbar, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "toolbar"),
            "expected role=toolbar, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"cn-toolbar"),
            "missing toolbar style class in: {class_val}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing custom token `tracking-wide` in: {class_val}"
        );

        for (const_val, expected_cn) in [
            (TOOLBAR_BASE_CLASS, "cn-toolbar"),
            (TOOLBAR_BUTTON_BASE_CLASS, "cn-toolbar-button"),
            (TOOLBAR_LINK_BASE_CLASS, "cn-toolbar-link"),
            (TOOLBAR_SEPARATOR_BASE_CLASS, "cn-toolbar-separator"),
            (TOOLBAR_TOGGLE_GROUP_BASE_CLASS, "cn-toolbar-toggle-group"),
            (TOOLBAR_TOGGLE_ITEM_BASE_CLASS, "cn-toolbar-toggle-item"),
        ] {
            assert!(
                const_val.split_whitespace().any(|t| t == expected_cn),
                "missing `{expected_cn}` in: {const_val}"
            );
        }
    }

    #[test]
    fn toolbar_compound_parts_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Toolbar {
                    ToolbarButton { "Undo" }
                    ToolbarSeparator {}
                    ToolbarToggleGroup {
                        r#type: ToolbarToggleGroupMode::Multiple,
                        default_values: vec!["bold".to_string()],
                        ToolbarToggleItem { value: "bold", "B" }
                        ToolbarToggleItem { value: "italic", "I" }
                    }
                    ToolbarSeparator { decorative: true }
                    ToolbarLink { href: "#help", "Help" }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
