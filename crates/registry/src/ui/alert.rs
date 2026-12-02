#![forbid(unsafe_code)]

//! Alert component family (`Alert`, `AlertTitle`, `AlertDescription`, `AlertAction`).

use dioxus::prelude::*;

use crate::utils::cn;

/// Visual variants for [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

impl AlertVariant {
    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-alert-variant-default",
            Self::Destructive => "cn-alert-variant-destructive",
        }
    }
}

/// Properties for [`Alert`].
#[derive(Props, Clone, PartialEq)]
pub struct AlertProps {
    /// Visual style variant.
    #[props(default)]
    pub variant: AlertVariant,
    /// Blitz `:has(>svg)` mitigation: applies icon grid columns and sets `data-has-icon="true"`.
    #[props(default)]
    pub has_icon: bool,
    /// Blitz `:has([data-slot=alert-action])` mitigation: applies trailing action padding and sets `data-has-action="true"`.
    #[props(default)]
    pub has_action: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Alert contents.
    #[props(default)]
    pub children: Element,
}

/// Displays a callout for user attention.
#[component]
pub fn Alert(props: AlertProps) -> Element {
    let class = cn([
        "cn-alert group/alert relative w-full",
        props.variant.variant_class(),
        if props.has_icon {
            "grid grid-cols-[auto_1fr] gap-x-2.5"
        } else {
            ""
        },
        if props.has_action { "pr-18" } else { "" },
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "alert",
            role: "alert",
            "data-has-icon": props.has_icon.then_some("true"),
            "data-has-action": props.has_action.then_some("true"),
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct AlertTitleProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title contents.
    #[props(default)]
    pub children: Element,
}

/// Heading inside an [`Alert`].
#[component]
pub fn AlertTitle(props: AlertTitleProps) -> Element {
    let class = cn([
        "cn-alert-title group-data-[has-icon=true]/alert:col-start-2 [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "alert-title",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct AlertDescriptionProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Description contents.
    #[props(default)]
    pub children: Element,
}

/// Body text inside an [`Alert`].
#[component]
pub fn AlertDescription(props: AlertDescriptionProps) -> Element {
    let class = cn([
        "cn-alert-description [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "alert-description",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertAction`].
#[derive(Props, Clone, PartialEq)]
pub struct AlertActionProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Action contents.
    #[props(default)]
    pub children: Element,
}

/// Optional trailing action slot inside an [`Alert`].
#[component]
pub fn AlertAction(props: AlertActionProps) -> Element {
    let class = cn(["cn-alert-action", props.class.as_deref().unwrap_or("")]);

    rsx! {
        div {
            "data-slot": "alert-action",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}
