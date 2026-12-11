#![forbid(unsafe_code)]

//! Bubble component family (`BubbleGroup`, `Bubble`, `BubbleContent`, `BubbleReactions`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Visual variants for [`Bubble`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleVariant {
    #[default]
    Default,
    Secondary,
    Muted,
    Tinted,
    Outline,
    Ghost,
    Destructive,
}

impl BubbleVariant {
    /// Returns the lowercase variant name emitted in `data-variant`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Muted => "muted",
            Self::Tinted => "tinted",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-bubble-variant-default",
            Self::Secondary => "cn-bubble-variant-secondary",
            Self::Muted => "cn-bubble-variant-muted",
            Self::Tinted => "cn-bubble-variant-tinted",
            Self::Outline => "cn-bubble-variant-outline",
            Self::Ghost => "cn-bubble-variant-ghost",
            Self::Destructive => "cn-bubble-variant-destructive",
        }
    }
}

/// Horizontal alignment for [`Bubble`] and [`BubbleReactions`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleAlign {
    #[default]
    Start,
    End,
}

impl BubbleAlign {
    /// Returns the lowercase alignment name emitted in `data-align`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }

    /// Returns the `.cn-*` alignment marker class for [`BubbleReactions`].
    #[must_use]
    pub const fn reactions_class(self) -> &'static str {
        match self {
            Self::Start => "cn-bubble-reactions-align-start",
            Self::End => "cn-bubble-reactions-align-end",
        }
    }
}

/// Vertical side placement for [`BubbleReactions`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleReactionsSide {
    Top,
    #[default]
    Bottom,
}

impl BubbleReactionsSide {
    /// Returns the lowercase side name emitted in `data-side`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }

    /// Returns the `.cn-*` side marker class for [`BubbleReactions`].
    #[must_use]
    pub const fn reactions_class(self) -> &'static str {
        match self {
            Self::Top => "cn-bubble-reactions-side-top",
            Self::Bottom => "cn-bubble-reactions-side-bottom",
        }
    }
}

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
