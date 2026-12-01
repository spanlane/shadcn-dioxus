//! Pulsing placeholder skeleton component.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Properties for [`Skeleton`].
#[derive(Props, Clone, PartialEq)]
pub struct SkeletonProps {
    /// Additional CSS classes merged with the base skeleton styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded to the rendered `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional child content.
    #[props(default)]
    pub children: Element,
}

/// A pulsing loading placeholder surface (`data-slot="skeleton"`).
#[component]
pub fn Skeleton(props: SkeletonProps) -> Element {
    let class = cn([
        "cn-skeleton animate-pulse",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "skeleton", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
