#![forbid(unsafe_code)]

//! Alert component family (`Alert`, `AlertTitle`, `AlertDescription`, `AlertAction`).

use dioxus::prelude::*;

use crate::utils::cn;

pub use shadcn_core::variants::AlertVariant;

#[derive(Clone, Copy)]
struct AlertStyleContext {
    has_icon: Signal<bool>,
}

fn alert_class(
    variant: AlertVariant,
    has_icon: bool,
    has_action: bool,
    class: Option<&str>,
) -> String {
    cn([
        "cn-alert group/alert relative w-full",
        variant.variant_class(),
        if has_icon {
            "grid grid-cols-[auto_1fr]"
        } else {
            ""
        },
        if has_action { "pe-18" } else { "" },
        class.unwrap_or(""),
    ])
}

/// Properties for [`Alert`].
#[derive(Props, Clone, PartialEq)]
pub struct AlertProps {
    /// Visual style variant.
    #[props(default)]
    pub variant: AlertVariant,
    /// Legacy Blitz `:has(>svg)` compatibility flag: applies icon grid columns and sets
    /// `data-has-icon="true"` while deferring `gap-x-*` to per-style `has-[>svg]:gap-x-*` rules.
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
    let mut has_icon_sig = use_signal(|| props.has_icon);
    if *has_icon_sig.peek() != props.has_icon {
        has_icon_sig.set(props.has_icon);
    }
    use_context_provider(|| AlertStyleContext {
        has_icon: has_icon_sig,
    });

    let class = alert_class(
        props.variant,
        props.has_icon,
        props.has_action,
        props.class.as_deref(),
    );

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
    let has_icon = try_use_context::<AlertStyleContext>()
        .map(|ctx| *ctx.has_icon.read())
        .unwrap_or(false);
    let class = cn([
        "cn-alert-title group-data-[has-icon=true]/alert:col-start-2 [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground",
        if has_icon { "col-start-2" } else { "" },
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

pub use self::{
    Alert as Root,
    AlertProps as RootProps,
    AlertTitle as Title,
    AlertTitleProps as TitleProps,
    AlertDescription as Description,
    AlertDescriptionProps as DescriptionProps,
    AlertAction as Action,
    AlertActionProps as ActionProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_has_icon_does_not_emit_hardcoded_gap_x_override() {
        let with_icon = alert_class(AlertVariant::Default, true, false, None);
        let tokens: Vec<&str> = with_icon.split_whitespace().collect();
        assert!(tokens.contains(&"cn-alert"), "got: {with_icon}");
        assert!(
            tokens.contains(&"cn-alert-variant-default"),
            "got: {with_icon}"
        );
        assert!(tokens.contains(&"grid"), "got: {with_icon}");
        assert!(tokens.contains(&"grid-cols-[auto_1fr]"), "got: {with_icon}");
        assert!(
            !tokens.contains(&"gap-x-2.5"),
            "Alert must defer icon gap to per-style has-[>svg]:gap-x-* rules: {with_icon}"
        );

        let with_custom_gap = alert_class(AlertVariant::Destructive, true, true, Some("gap-x-4"));
        let custom_tokens: Vec<&str> = with_custom_gap.split_whitespace().collect();
        assert!(
            custom_tokens.contains(&"cn-alert-variant-destructive"),
            "got: {with_custom_gap}"
        );
        assert!(custom_tokens.contains(&"pe-18"), "got: {with_custom_gap}");
        assert!(custom_tokens.contains(&"gap-x-4"), "got: {with_custom_gap}");
    }
}
