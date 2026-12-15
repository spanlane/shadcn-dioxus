#![forbid(unsafe_code)]

//! Card component family (`Card`, `CardHeader`, `CardTitle`, `CardDescription`,
//! `CardAction`, `CardContent`, `CardFooter`).

use dioxus::prelude::*;

use crate::utils::cn;

pub use shadcn_core::variants::CardSize;

#[derive(Clone, Copy)]
struct CardStyleContext {
    size: Signal<CardSize>,
}

fn card_class(has_cover: bool, _has_footer: bool, class: Option<&str>) -> String {
    cn([
        "cn-card group/card flex flex-col",
        if has_cover { "pt-0" } else { "" },
        class.unwrap_or(""),
    ])
}

fn card_header_class(has_action: bool, has_description: bool, class: Option<&str>) -> String {
    cn([
        "cn-card-header group/card-header @container/card-header grid auto-rows-min items-start has-data-[slot=card-action]:grid-cols-[1fr_auto] has-data-[slot=card-description]:grid-rows-[auto_auto]",
        if has_action {
            "grid-cols-[1fr_auto]"
        } else {
            ""
        },
        if has_description {
            "grid-rows-[auto_auto]"
        } else {
            ""
        },
        class.unwrap_or(""),
    ])
}

/// Properties for [`Card`].
#[derive(Props, Clone, PartialEq)]
pub struct CardProps {
    /// Card density size (`Default` or `Sm`).
    #[props(default)]
    pub size: CardSize,
    /// Blitz `has-[>img:first-child]:pt-0` mitigation: applies `pt-0`.
    #[props(default)]
    pub has_cover: bool,
    /// Deprecated no-op retained for caller compatibility; native CSS `:has()` in
    /// per-style `.cn-card` rules now governs card bottom padding.
    #[props(default)]
    pub has_footer: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Card contents.
    #[props(default)]
    pub children: Element,
}

/// Displays a card with header, content, and footer.
#[component]
pub fn Card(props: CardProps) -> Element {
    let mut size_sig = use_signal(|| props.size);
    if *size_sig.peek() != props.size {
        size_sig.set(props.size);
    }
    use_context_provider(|| CardStyleContext { size: size_sig });

    let class = card_class(props.has_cover, props.has_footer, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "card",
            "data-size": props.size.as_str(),
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`CardHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct CardHeaderProps {
    /// Blitz `has-data-[slot=card-action]` mitigation: applies `grid-cols-[1fr_auto]`.
    #[props(default)]
    pub has_action: bool,
    /// Blitz `has-data-[slot=card-description]` mitigation: applies `grid-rows-[auto_auto]`.
    #[props(default)]
    pub has_description: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header contents.
    #[props(default)]
    pub children: Element,
}

/// Header section of a [`Card`].
#[component]
pub fn CardHeader(props: CardHeaderProps) -> Element {
    let class = card_header_class(
        props.has_action,
        props.has_description,
        props.class.as_deref(),
    );

    rsx! {
        div {
            "data-slot": "card-header",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`CardTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct CardTitleProps {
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

/// Title element inside a [`CardHeader`].
#[component]
pub fn CardTitle(props: CardTitleProps) -> Element {
    let card_size = try_use_context::<CardStyleContext>()
        .map(|ctx| *ctx.size.read())
        .unwrap_or(CardSize::Default);
    let size_class = match card_size {
        CardSize::Sm => "text-sm",
        CardSize::Default => "",
    };
    let class = cn([
        "cn-card-title cn-font-heading",
        size_class,
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "card-title",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`CardDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct CardDescriptionProps {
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

/// Secondary description text inside a [`CardHeader`].
#[component]
pub fn CardDescription(props: CardDescriptionProps) -> Element {
    let class = cn(["cn-card-description", props.class.as_deref().unwrap_or("")]);

    rsx! {
        div {
            "data-slot": "card-description",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`CardAction`].
#[derive(Props, Clone, PartialEq)]
pub struct CardActionProps {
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

/// Trailing action slot positioned in the top-right cell of a [`CardHeader`].
#[component]
pub fn CardAction(props: CardActionProps) -> Element {
    let class = cn([
        "cn-card-action col-start-2 row-span-2 row-start-1 self-start justify-self-end",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "card-action",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`CardContent`].
#[derive(Props, Clone, PartialEq)]
pub struct CardContentProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Main body contents.
    #[props(default)]
    pub children: Element,
}

/// Primary content area of a [`Card`].
#[component]
pub fn CardContent(props: CardContentProps) -> Element {
    let class = cn(["cn-card-content", props.class.as_deref().unwrap_or("")]);

    rsx! {
        div {
            "data-slot": "card-content",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`CardFooter`].
#[derive(Props, Clone, PartialEq)]
pub struct CardFooterProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Footer contents.
    #[props(default)]
    pub children: Element,
}

/// Footer bar of a [`Card`].
#[component]
pub fn CardFooter(props: CardFooterProps) -> Element {
    let class = cn([
        "cn-card-footer flex items-center",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "card-footer",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

pub use self::{
    Card as Root,
    CardProps as RootProps,
    CardHeader as Header,
    CardHeaderProps as HeaderProps,
    CardTitle as Title,
    CardTitleProps as TitleProps,
    CardDescription as Description,
    CardDescriptionProps as DescriptionProps,
    CardAction as Action,
    CardActionProps as ActionProps,
    CardContent as Content,
    CardContentProps as ContentProps,
    CardFooter as Footer,
    CardFooterProps as FooterProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_mitigation_props_emit_expected_padding_classes() {
        let base = card_class(false, false, None);
        let base_tokens: Vec<&str> = base.split_whitespace().collect();
        assert!(base_tokens.contains(&"flex"), "got: {base}");
        assert!(!base_tokens.contains(&"pt-0"), "got: {base}");
        assert!(!base_tokens.contains(&"pb-0"), "got: {base}");

        let with_both = card_class(true, true, None);
        let both_tokens: Vec<&str> = with_both.split_whitespace().collect();
        assert!(both_tokens.contains(&"pt-0"), "got: {with_both}");
        assert!(
            !both_tokens.contains(&"pb-0"),
            "has_footer is a no-op so per-style card bottom padding is preserved: {with_both}"
        );

        let caller_pb = card_class(false, true, Some("pb-0"));
        let caller_pb_tokens: Vec<&str> = caller_pb.split_whitespace().collect();
        assert!(caller_pb_tokens.contains(&"pb-0"), "got: {caller_pb}");

        let overridden = card_class(true, false, Some("pt-6"));
        let overridden_tokens: Vec<&str> = overridden.split_whitespace().collect();
        assert!(overridden_tokens.contains(&"pt-6"), "got: {overridden}");
        assert!(
            !overridden_tokens.contains(&"pt-0"),
            "caller pt-6 should override pt-0: {overridden}"
        );
    }

    #[test]
    fn card_header_mitigation_props_emit_grid_classes() {
        let default_header = card_header_class(false, false, None);
        let default_tokens: Vec<&str> = default_header.split_whitespace().collect();
        assert!(!default_tokens.contains(&"grid-cols-[1fr_auto]"));
        assert!(!default_tokens.contains(&"grid-rows-[auto_auto]"));

        let full_header = card_header_class(true, true, None);
        let full_tokens: Vec<&str> = full_header.split_whitespace().collect();
        assert!(
            full_tokens.contains(&"grid-cols-[1fr_auto]"),
            "got: {full_header}"
        );
        assert!(
            full_tokens.contains(&"grid-rows-[auto_auto]"),
            "got: {full_header}"
        );
    }
}
