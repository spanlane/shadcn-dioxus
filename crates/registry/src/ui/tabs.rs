//! Tabs navigation components wrapping `monoxus::tabs`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::tabs::{TabsActivationMode, TabsDirection, TabsOrientation};

const TABS_BASE_CLASS: &str = "cn-tabs group/tabs flex data-horizontal:flex-col";
const TABS_LIST_BASE_CLASS: &str = "cn-tabs-list group/tabs-list inline-flex w-fit items-center justify-center text-muted-foreground group-data-vertical/tabs:h-fit group-data-vertical/tabs:flex-col";
const TABS_TRIGGER_BASE_CLASS: &str = "cn-tabs-trigger relative inline-flex h-[calc(100%-1px)] flex-1 items-center justify-center whitespace-nowrap text-foreground/60 transition-all group-data-vertical/tabs:w-full group-data-vertical/tabs:justify-start hover:text-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50 dark:text-muted-foreground dark:hover:text-foreground [&_svg]:pointer-events-none [&_svg]:shrink-0 group-data-[variant=line]/tabs-list:bg-transparent group-data-[variant=line]/tabs-list:data-active:bg-transparent dark:group-data-[variant=line]/tabs-list:data-active:border-transparent dark:group-data-[variant=line]/tabs-list:data-active:bg-transparent data-active:bg-background data-active:text-foreground dark:data-active:border-input dark:data-active:bg-input/30 dark:data-active:text-foreground after:absolute after:bg-foreground after:opacity-0 after:transition-opacity group-data-horizontal/tabs:after:inset-x-0 group-data-horizontal/tabs:after:bottom-[-5px] group-data-horizontal/tabs:after:h-0.5 group-data-vertical/tabs:after:inset-y-0 group-data-vertical/tabs:after:-right-1 group-data-vertical/tabs:after:w-0.5 group-data-[variant=line]/tabs-list:data-active:after:opacity-100";
const TABS_CONTENT_BASE_CLASS: &str = "cn-tabs-content flex-1 outline-none";

/// Visual style variants for [`TabsList`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsListVariant {
    #[default]
    Default,
    Line,
}

impl TabsListVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Line => "line",
        }
    }

    /// Returns the `.cn-*` and variant utility tokens for this variant.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-tabs-list-variant-default bg-muted",
            Self::Line => "cn-tabs-list-variant-line gap-1 bg-transparent",
        }
    }
}

/// Computes the merged Tailwind class list for [`TabsList`] given its variant and
/// optional caller class override.
#[must_use]
pub fn tabs_list_variants(variant: TabsListVariant, class: Option<&str>) -> String {
    crate::utils::cn([
        TABS_LIST_BASE_CLASS,
        variant.cn_class(),
        class.unwrap_or_default(),
    ])
}

/// Properties for [`Tabs`].
#[derive(Clone, PartialEq, Props)]
pub struct TabsProps {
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
    #[props(default)]
    pub orientation: TabsOrientation,
    #[props(default)]
    pub dir: Option<TabsDirection>,
    #[props(default)]
    pub activation_mode: Option<TabsActivationMode>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Layered sections of content displayed one panel at a time, wrapping `monoxus::tabs::TabsRoot`.
#[component]
pub fn Tabs(props: TabsProps) -> Element {
    let merged_class = crate::utils::cn2(TABS_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "tabs", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::tabs::TabsRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            orientation: Some(props.orientation),
            dir: props.dir,
            activation_mode: props.activation_mode,
            disabled: props.disabled,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`TabsList`].
#[derive(Clone, PartialEq, Props)]
pub struct TabsListProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub variant: TabsListVariant,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Container for [`TabsTrigger`] buttons wrapping `monoxus::tabs::TabsList`.
#[component]
pub fn TabsList(props: TabsListProps) -> Element {
    let merged_class = tabs_list_variants(props.variant, props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "tabs-list", None, false),
            Attribute::new("data-variant", props.variant.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::tabs::TabsList {
            id: props.id,
            class: merged_class,
            style: props.style,
            loop_focus: props.loop_focus,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`TabsTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct TabsTriggerProps {
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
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

/// Interactive tab button activating its associated [`TabsContent`].
#[component]
pub fn TabsTrigger(props: TabsTriggerProps) -> Element {
    let merged_class = crate::utils::cn2(TABS_TRIGGER_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "tabs-trigger", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::tabs::TabsTrigger {
            value: props.value,
            disabled: props.disabled,
            id: props.id,
            class: merged_class,
            style: props.style,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`TabsContent`].
#[derive(Clone, PartialEq, Props)]
pub struct TabsContentProps {
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub tabindex: Option<i32>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Panel displaying content for the active [`TabsTrigger`].
#[component]
pub fn TabsContent(props: TabsContentProps) -> Element {
    let merged_class = crate::utils::cn2(TABS_CONTENT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "tabs-content", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::tabs::TabsContent {
            value: props.value,
            force_mount: props.force_mount,
            id: props.id,
            class: merged_class,
            style: props.style,
            tabindex: props.tabindex,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_list_variants_composes_base_variant_and_override() {
        assert_eq!(TabsListVariant::default(), TabsListVariant::Default);
        assert_eq!(TabsListVariant::Default.as_str(), "default");
        assert_eq!(TabsListVariant::Line.as_str(), "line");

        let default_classes = tabs_list_variants(TabsListVariant::Default, None);
        let default_tokens: Vec<&str> = default_classes.split_whitespace().collect();
        assert!(default_tokens.contains(&"inline-flex"));
        for token in TabsListVariant::Default.cn_class().split_whitespace() {
            assert!(
                default_tokens.contains(&token),
                "missing default token `{token}` in: {default_classes}"
            );
        }

        let line_classes = tabs_list_variants(TabsListVariant::Line, Some("tracking-wide"));
        let line_tokens: Vec<&str> = line_classes.split_whitespace().collect();
        for token in TabsListVariant::Line.cn_class().split_whitespace() {
            assert!(
                line_tokens.contains(&token),
                "missing line token `{token}` in: {line_classes}"
            );
        }
        assert!(line_tokens.contains(&"tracking-wide"));
    }

    #[test]
    fn tabs_mounts_and_emits_data_variant_and_slots() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Tabs {
                        default_value: "account",
                        TabsList {
                            variant: TabsListVariant::Line,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let mut out = captured.borrow_mut();
                                for attr in &attrs {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! { div { ..attrs } }
                            }),
                            TabsTrigger { value: "account", "Account" }
                            TabsTrigger { value: "password", "Password" }
                        }
                        TabsContent { value: "account", "Account panel" }
                        TabsContent { value: "password", "Password panel" }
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
                .any(|(k, v)| k == "data-slot" && v == "tabs-list"),
            "expected data-slot=tabs-list, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-variant" && v == "line"),
            "expected data-variant=line, got: {attrs:?}"
        );
    }
}
