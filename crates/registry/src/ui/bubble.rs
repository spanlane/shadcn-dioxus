#![forbid(unsafe_code)]

//! Bubble component family (`BubbleGroup`, `Bubble`, `BubbleContent`, `BubbleReactions`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

pub use shadcn_core::variants::{BubbleVariant, BubbleAlign, BubbleReactionsSide};

/// Properties for [`BubbleGroup`].
#[derive(Props, Clone, PartialEq)]
pub struct BubbleGroupProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Grouped bubble elements.
    #[props(default)]
    pub children: Element,
}

/// Vertical container grouping consecutive [`Bubble`] items.
#[component]
pub fn BubbleGroup(props: BubbleGroupProps) -> Element {
    let class = cn([
        "cn-bubble-group flex min-w-0 flex-col",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "bubble-group",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`Bubble`].
#[derive(Props, Clone, PartialEq)]
pub struct BubbleProps {
    /// Visual style variant.
    #[props(default)]
    pub variant: BubbleVariant,
    /// Horizontal alignment (`Start` by default).
    #[props(default)]
    pub align: BubbleAlign,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Bubble contents.
    #[props(default)]
    pub children: Element,
}

/// Chat/message bubble container.
#[component]
pub fn Bubble(props: BubbleProps) -> Element {
    let class = cn([
        "cn-bubble group/bubble relative flex w-fit min-w-0 flex-col",
        props.variant.variant_class(),
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "bubble",
            "data-variant": props.variant.as_str(),
            "data-align": props.align.as_str(),
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`BubbleContent`].
#[derive(Props, Clone, PartialEq)]
pub struct BubbleContentProps {
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<div>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Content body.
    #[props(default)]
    pub children: Element,
}

/// Primary content surface inside a [`Bubble`].
#[component]
pub fn BubbleContent(props: BubbleContentProps) -> Element {
    let merged_class = cn([
        "cn-bubble-content w-fit max-w-full min-w-0 overflow-hidden wrap-break-word [button]:text-start [button,a]:transition-colors",
        props.class.as_deref().unwrap_or(""),
    ]);

    let base = vec![
        Attribute::new("data-slot", "bubble-content", None, false),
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

/// Properties for [`BubbleReactions`].
#[derive(Props, Clone, PartialEq)]
pub struct BubbleReactionsProps {
    /// Vertical side placement (`Bottom` by default).
    #[props(default)]
    pub side: BubbleReactionsSide,
    /// Horizontal alignment (`End` by default).
    #[props(default = BubbleAlign::End)]
    pub align: BubbleAlign,
    /// Blitz `has-[button]:p-0` mitigation: applies `p-0` and `data-interactive="true"`.
    #[props(default)]
    pub interactive: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Reaction pills or buttons.
    #[props(default)]
    pub children: Element,
}

/// Floating reaction bar attached to a [`Bubble`].
#[component]
pub fn BubbleReactions(props: BubbleReactionsProps) -> Element {
    let class = cn([
        "cn-bubble-reactions absolute z-10 flex w-fit items-center justify-center",
        props.side.reactions_class(),
        props.align.reactions_class(),
        if props.interactive { "p-0" } else { "" },
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "bubble-reactions",
            "data-align": props.align.as_str(),
            "data-side": props.side.as_str(),
            "data-interactive": props.interactive.then_some("true"),
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

pub use self::{
    BubbleGroup as Group,
    BubbleGroupProps as GroupProps,
    Bubble as Root,
    BubbleProps as RootProps,
    BubbleContent as Content,
    BubbleContentProps as ContentProps,
    BubbleReactions as Reactions,
    BubbleReactionsProps as ReactionsProps,
};
