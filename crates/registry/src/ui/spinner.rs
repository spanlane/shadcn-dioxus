//! Accessible loading spinner SVG component.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Properties for [`Spinner`].
#[derive(Props, Clone, PartialEq)]
pub struct SpinnerProps {
    /// Additional CSS classes merged with `"size-4 animate-spin"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional SVG and global HTML attributes forwarded to the root `<svg>`.
    #[props(extends = SvgAttributes, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// An animated loading indicator (`role="status"`, `aria-label="Loading"`) using the Lucide
/// `loader-2` geometry without a conflicting `aria-hidden="true"` attribute.
#[component]
pub fn Spinner(props: SpinnerProps) -> Element {
    let class = cn([
        "size-4 animate-spin",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("xmlns", "http://www.w3.org/2000/svg", None, false),
        Attribute::new("viewBox", "0 0 24 24", None, false),
        Attribute::new("fill", "none", None, false),
        Attribute::new("stroke", "currentColor", None, false),
        Attribute::new("stroke-width", "2", None, false),
        Attribute::new("stroke-linecap", "round", None, false),
        Attribute::new("stroke-linejoin", "round", None, false),
        Attribute::new("data-slot", "spinner", None, false),
        Attribute::new("role", "status", None, false),
        Attribute::new("aria-label", "Loading", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        svg {
            ..merged,
            path { d: "M21 12a9 9 0 1 1-6.219-8.56" }
        }
    }
}
