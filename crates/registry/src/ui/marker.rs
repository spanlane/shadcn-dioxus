#![forbid(unsafe_code)]

//! Marker component family (`Marker`, `MarkerIcon`, `MarkerContent`, `MarkerVariant`, `marker_variants`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Visual variants for [`Marker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerVariant {
    #[default]
    Default,
    Separator,
    Border,
}

impl MarkerVariant {
    /// Returns the lowercase variant name emitted in `data-variant`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Separator => "separator",
            Self::Border => "border",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-marker-variant-default",
            Self::Separator => "cn-marker-variant-separator",
            Self::Border => "cn-marker-variant-border",
        }
    }
}

/// Computes the merged Tailwind class list for a [`Marker`].
#[must_use]
pub fn marker_variants(variant: MarkerVariant, class: Option<&str>) -> String {
    cn([
        "cn-marker group/marker relative flex w-full items-center",
        variant.variant_class(),
        class.unwrap_or(""),
    ])
}

/// Properties for [`Marker`].
#[derive(Props, Clone, PartialEq)]
pub struct MarkerProps {
    /// Visual style variant (`Default`, `Separator`, or `Border`).
    #[props(default)]
    pub variant: MarkerVariant,
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<div>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Marker contents.
    #[props(default)]
    pub children: Element,
}

/// Displays a timeline or list divider marker.
#[component]
pub fn Marker(props: MarkerProps) -> Element {
    let merged_class = marker_variants(props.variant, props.class.as_deref());

    let base = vec![
        Attribute::new("data-slot", "marker", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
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

/// Properties for [`MarkerIcon`].
#[derive(Props, Clone, PartialEq)]
pub struct MarkerIconProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Icon element.
    #[props(default)]
    pub children: Element,
}

/// Decorative icon slot inside a [`Marker`].
#[component]
pub fn MarkerIcon(props: MarkerIconProps) -> Element {
    let class = cn([
        "cn-marker-icon shrink-0",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        span {
            "data-slot": "marker-icon",
            "aria-hidden": "true",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`MarkerContent`].
#[derive(Props, Clone, PartialEq)]
pub struct MarkerContentProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Text or inline content.
    #[props(default)]
    pub children: Element,
}

/// Label content inside a [`Marker`].
#[component]
pub fn MarkerContent(props: MarkerContentProps) -> Element {
    let class = cn([
        "cn-marker-content min-w-0 wrap-break-word",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        span {
            "data-slot": "marker-content",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}
