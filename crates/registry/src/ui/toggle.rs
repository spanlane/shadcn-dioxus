//! Toggle button component and variant class helpers.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

const TOGGLE_BASE_CLASS: &str = "cn-toggle group/toggle inline-flex items-center justify-center whitespace-nowrap outline-none hover:bg-muted focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";

/// Visual style variants for [`Toggle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

impl ToggleVariant {
    /// Returns the canonical variant name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }

    /// Returns the `.cn-*` style marker token for this variant.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-toggle-variant-default",
            Self::Outline => "cn-toggle-variant-outline",
        }
    }
}

/// Size variants for [`Toggle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl ToggleSize {
    /// Returns the canonical size name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }

    /// Returns the `.cn-*` style marker token for this size.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-toggle-size-default",
            Self::Sm => "cn-toggle-size-sm",
            Self::Lg => "cn-toggle-size-lg",
        }
    }
}

/// Computes the merged Tailwind class list for a toggle given its variant, size,
/// and optional caller class override.
#[must_use]
pub fn toggle_variants(variant: ToggleVariant, size: ToggleSize, class: Option<&str>) -> String {
    crate::utils::cn([
        TOGGLE_BASE_CLASS,
        variant.cn_class(),
        size.cn_class(),
        class.unwrap_or_default(),
    ])
}

/// Properties for [`Toggle`].
#[derive(Clone, PartialEq, Props)]
pub struct ToggleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub variant: ToggleVariant,
    #[props(default)]
    pub size: ToggleSize,
    #[props(default)]
    pub pressed: Option<bool>,
    #[props(default = false)]
    pub default_pressed: bool,
    #[props(default)]
    pub on_pressed_change: Option<EventHandler<bool>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Two-state toggle button component wrapping `monoxus::Toggle`.
#[component]
pub fn Toggle(props: ToggleProps) -> Element {
    let merged_class = toggle_variants(props.variant, props.size, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "toggle", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::Toggle {
            id: props.id,
            class: merged_class,
            style: props.style,
            pressed: props.pressed,
            default_pressed: props.default_pressed,
            on_pressed_change: props.on_pressed_change,
            disabled: props.disabled,
            invalid: props.invalid,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_variants_composes_base_variant_size_and_override() {
        assert_eq!(ToggleVariant::default(), ToggleVariant::Default);
        assert_eq!(ToggleSize::default(), ToggleSize::Default);

        let default_classes =
            toggle_variants(ToggleVariant::default(), ToggleSize::default(), None);
        let default_tokens: Vec<&str> = default_classes.split_whitespace().collect();
        assert!(default_tokens.contains(&"inline-flex"));
        for token in ToggleVariant::Default
            .cn_class()
            .split_whitespace()
            .chain(ToggleSize::Default.cn_class().split_whitespace())
        {
            assert!(
                default_tokens.contains(&token),
                "missing default token `{token}` in: {default_classes}"
            );
        }

        let custom = toggle_variants(
            ToggleVariant::Outline,
            ToggleSize::Lg,
            Some("tracking-wide"),
        );
        let custom_tokens: Vec<&str> = custom.split_whitespace().collect();
        for token in ToggleVariant::Outline
            .cn_class()
            .split_whitespace()
            .chain(ToggleSize::Lg.cn_class().split_whitespace())
        {
            assert!(
                custom_tokens.contains(&token),
                "missing custom token `{token}` in: {custom}"
            );
        }
        assert!(custom_tokens.contains(&"tracking-wide"));
    }
}
