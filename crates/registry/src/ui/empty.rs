#![forbid(unsafe_code)]

//! Empty state component family (`Empty`, `EmptyHeader`, `EmptyMedia`,
//! `EmptyTitle`, `EmptyDescription`, `EmptyContent`).

use dioxus::prelude::*;

use crate::utils::cn;

/// Visual variants for [`EmptyMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyMediaVariant {
    #[default]
    Default,
    Icon,
}

impl EmptyMediaVariant {
    /// Returns the lowercase variant name emitted in `data-variant`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-empty-media-default",
            Self::Icon => "cn-empty-media-icon",
        }
    }
}

/// Properties for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty state contents.
    #[props(default)]
    pub children: Element,
}

/// Displays an empty state placeholder container.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    let class = cn([
        "cn-empty flex w-full min-w-0 flex-1 flex-col items-center justify-center text-center text-balance",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "empty",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`EmptyHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyHeaderProps {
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

/// Centered header group inside an [`Empty`] container.
#[component]
pub fn EmptyHeader(props: EmptyHeaderProps) -> Element {
    let class = cn([
        "cn-empty-header flex max-w-sm flex-col items-center",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "empty-header",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`EmptyMedia`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyMediaProps {
    /// Visual style variant (`Default` or `Icon`).
    #[props(default)]
    pub variant: EmptyMediaVariant,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Icon or media element.
    #[props(default)]
    pub children: Element,
}

/// Media or icon wrapper inside an [`EmptyHeader`].
#[component]
pub fn EmptyMedia(props: EmptyMediaProps) -> Element {
    let class = cn([
        "cn-empty-media flex shrink-0 items-center justify-center [&_svg]:pointer-events-none [&_svg]:shrink-0",
        props.variant.variant_class(),
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "empty-icon",
            "data-variant": props.variant.as_str(),
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`EmptyTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyTitleProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title text.
    #[props(default)]
    pub children: Element,
}

/// Heading inside an [`EmptyHeader`].
#[component]
pub fn EmptyTitle(props: EmptyTitleProps) -> Element {
    let class = cn([
        "cn-empty-title cn-font-heading",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "empty-title",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`EmptyDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyDescriptionProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Description text.
    #[props(default)]
    pub children: Element,
}

/// Supporting description inside an [`EmptyHeader`].
#[component]
pub fn EmptyDescription(props: EmptyDescriptionProps) -> Element {
    let class = cn([
        "cn-empty-description text-muted-foreground [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "empty-description",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`EmptyContent`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyContentProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Action or auxiliary contents.
    #[props(default)]
    pub children: Element,
}

/// Action/content container inside an [`Empty`] state.
#[component]
pub fn EmptyContent(props: EmptyContentProps) -> Element {
    let class = cn([
        "cn-empty-content flex w-full max-w-sm min-w-0 flex-col items-center text-balance",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            "data-slot": "empty-content",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}
