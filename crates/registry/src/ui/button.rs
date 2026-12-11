//! Button component and variant class helpers.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::button::ButtonType;

const BUTTON_BASE_CLASS: &str = "cn-button group/button inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-all outline-none select-none disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 data-disabled:pointer-events-none data-disabled:opacity-50 data-[pending]:pointer-events-none data-[pending]:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0";

/// Visual style variants for [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}

impl ButtonVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
            Self::Link => "link",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::Default => 0,
            Self::Outline => 1,
            Self::Secondary => 2,
            Self::Ghost => 3,
            Self::Destructive => 4,
            Self::Link => 5,
        }
    }

    /// Returns the `.cn-*` style marker token for this variant.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-button-variant-default",
            Self::Outline => "cn-button-variant-outline",
            Self::Secondary => "cn-button-variant-secondary",
            Self::Ghost => "cn-button-variant-ghost",
            Self::Destructive => "cn-button-variant-destructive",
            Self::Link => "cn-button-variant-link",
        }
    }
}

/// Size variants for [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    #[default]
    Default,
    Xs,
    Sm,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

impl ButtonSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Lg => "lg",
            Self::Icon => "icon",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
            Self::IconLg => "icon-lg",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::Default => 0,
            Self::Xs => 1,
            Self::Sm => 2,
            Self::Lg => 3,
            Self::Icon => 4,
            Self::IconXs => 5,
            Self::IconSm => 6,
            Self::IconLg => 7,
        }
    }

    /// Returns the `.cn-*` style marker token for this size.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-button-size-default",
            Self::Xs => "cn-button-size-xs",
            Self::Sm => "cn-button-size-sm",
            Self::Lg => "cn-button-size-lg",
            Self::Icon => "cn-button-size-icon",
            Self::IconXs => "cn-button-size-icon-xs",
            Self::IconSm => "cn-button-size-icon-sm",
            Self::IconLg => "cn-button-size-icon-lg",
        }
    }
}

fn cached_button_base(variant: ButtonVariant, size: ButtonSize) -> &'static str {
    static CACHE: [std::sync::OnceLock<String>; 48] = [const { std::sync::OnceLock::new() }; 48];
    let idx = variant.index() * 8 + size.index();
    CACHE[idx]
        .get_or_init(|| {
            crate::utils::cn([BUTTON_BASE_CLASS, variant.cn_class(), size.cn_class()])
        })
        .as_str()
}

/// Computes the merged Tailwind class list for a button given its variant, size,
/// and optional caller class override.
#[must_use]
pub fn button_variants(variant: ButtonVariant, size: ButtonSize, class: Option<&str>) -> String {
    crate::utils::cn2(cached_button_base(variant, size), class)
}

/// Properties for [`Button`].
#[derive(Clone, PartialEq, Props)]
pub struct ButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub gui_test_id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub variant: ButtonVariant,
    #[props(default)]
    pub size: ButtonSize,
    #[props(default)]
    pub r#type: ButtonType,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub pending: bool,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub target: Option<String>,
    #[props(default, into)]
    pub rel: Option<String>,
    #[props(default)]
    pub on_press: Option<EventHandler<()>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Styled button component wrapping `monoxus::Button`.
#[component]
pub fn Button(props: ButtonProps) -> Element {
    let resolved_id = props.id.or_else(|| props.gui_test_id.clone());
    let merged_class = button_variants(props.variant, props.size, props.class.as_deref());

    let mut slot_attrs = Vec::with_capacity(4);
    slot_attrs.push(Attribute::new("data-slot", "button", None, false));
    slot_attrs.push(Attribute::new(
        "data-variant",
        props.variant.as_str(),
        None,
        false,
    ));
    slot_attrs.push(Attribute::new(
        "data-size",
        props.size.as_str(),
        None,
        false,
    ));
    if let Some(gui_test_id) = props.gui_test_id {
        slot_attrs.push(Attribute::new("data-gui-test-id", gui_test_id, None, false));
    }
    let attributes = merge_props(slot_attrs, props.attributes);

    rsx! {
        monoxus::Button {
            id: resolved_id,
            class: merged_class,
            style: props.style,
            r#type: props.r#type,
            disabled: props.disabled,
            pending: props.pending,
            href: props.href,
            target: props.target,
            rel: props.rel,
            on_press: props.on_press,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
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
    fn button_variant_and_size_defaults() {
        assert_eq!(ButtonVariant::default(), ButtonVariant::Default);
        assert_eq!(ButtonSize::default(), ButtonSize::Default);
        assert_eq!(ButtonVariant::Default.as_str(), "default");
        assert_eq!(ButtonVariant::Destructive.as_str(), "destructive");
        assert_eq!(ButtonSize::IconXs.as_str(), "icon-xs");
        assert_eq!(ButtonSize::IconSm.as_str(), "icon-sm");
        assert_eq!(ButtonSize::IconLg.as_str(), "icon-lg");
    }

    #[test]
    fn button_variants_composes_base_variant_size_and_override() {
        let default_classes =
            button_variants(ButtonVariant::default(), ButtonSize::default(), None);
        let default_tokens: Vec<&str> = default_classes.split_whitespace().collect();
        assert!(default_tokens.contains(&"inline-flex"));
        for required in [
            "disabled:pointer-events-none",
            "disabled:opacity-50",
            "aria-disabled:pointer-events-none",
            "aria-disabled:opacity-50",
            "data-disabled:pointer-events-none",
            "data-disabled:opacity-50",
            "data-[pending]:pointer-events-none",
            "data-[pending]:opacity-50",
        ] {
            assert!(
                default_tokens.contains(&required),
                "missing required disabled/pending token `{required}` in: {default_classes}"
            );
        }
        for token in ButtonVariant::Default
            .cn_class()
            .split_whitespace()
            .chain(ButtonSize::Default.cn_class().split_whitespace())
        {
            assert!(
                default_tokens.contains(&token),
                "missing default token `{token}` in: {default_classes}"
            );
        }

        let custom = button_variants(
            ButtonVariant::Outline,
            ButtonSize::IconLg,
            Some("tracking-wide"),
        );
        let custom_tokens: Vec<&str> = custom.split_whitespace().collect();
        for token in ButtonVariant::Outline
            .cn_class()
            .split_whitespace()
            .chain(ButtonSize::IconLg.cn_class().split_whitespace())
        {
            assert!(
                custom_tokens.contains(&token),
                "missing custom token `{token}` in: {custom}"
            );
        }
        assert!(custom_tokens.contains(&"tracking-wide"));
        assert_eq!(
            button_variants(ButtonVariant::Default, ButtonSize::Default, Some("   ")),
            default_classes
        );
    }
}
