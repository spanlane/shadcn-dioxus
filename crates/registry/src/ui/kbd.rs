#![forbid(unsafe_code)]

//! Keyboard shortcut components (`Kbd`, `KbdGroup`).

use dioxus::prelude::*;

use crate::utils::cn;

/// Properties for [`Kbd`].
#[derive(Props, Clone, PartialEq)]
pub struct KbdProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<kbd>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Keycap label contents.
    #[props(default)]
    pub children: Element,
}

/// Displays a keyboard keycap indicator.
#[component]
pub fn Kbd(props: KbdProps) -> Element {
    let class = cn([
        "cn-kbd pointer-events-none inline-flex items-center justify-center select-none",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        kbd {
            "data-slot": "kbd",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`KbdGroup`].
#[derive(Props, Clone, PartialEq)]
pub struct KbdGroupProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<kbd>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Grouped [`Kbd`] elements.
    #[props(default)]
    pub children: Element,
}

/// Groups multiple [`Kbd`] elements into a shortcut sequence.
#[component]
pub fn KbdGroup(props: KbdGroupProps) -> Element {
    let class = cn([
        "cn-kbd-group inline-flex items-center",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        kbd {
            "data-slot": "kbd-group",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

pub use self::{
    Kbd as Root,
    KbdProps as RootProps,
    KbdGroup as Group,
    KbdGroupProps as GroupProps,
};
