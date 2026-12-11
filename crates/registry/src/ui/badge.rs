#![forbid(unsafe_code)]

//! Badge component (`Badge`, `BadgeVariant`, `badge_variants`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Visual variants for [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

impl BadgeVariant {
    /// Returns the lowercase variant name emitted in `data-variant`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Link => "link",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-badge-variant-default",
            Self::Secondary => "cn-badge-variant-secondary",
            Self::Destructive => "cn-badge-variant-destructive",
            Self::Outline => "cn-badge-variant-outline",
            Self::Ghost => "cn-badge-variant-ghost",
            Self::Link => "cn-badge-variant-link",
        }
    }
}

/// Computes the merged Tailwind class list for a [`Badge`].
#[must_use]
pub fn badge_variants(variant: BadgeVariant, class: Option<&str>) -> String {
    cn([
        "cn-badge group/badge inline-flex w-fit shrink-0 items-center justify-center overflow-hidden whitespace-nowrap focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 [&>svg]:pointer-events-none",
        variant.variant_class(),
        class.unwrap_or(""),
    ])
}

fn badge_class(
    variant: BadgeVariant,
    icon_start: bool,
    icon_end: bool,
    class: Option<&str>,
) -> String {
    let base = badge_variants(variant, None);
    cn([
        base.as_str(),
        if icon_start { "ps-1.5" } else { "" },
        if icon_end { "pe-1.5" } else { "" },
        class.unwrap_or(""),
    ])
}

/// Properties for [`Badge`].
#[derive(Props, Clone, PartialEq)]
pub struct BadgeProps {
    /// Visual style variant.
    #[props(default)]
    pub variant: BadgeVariant,
    /// Blitz `has-data-[icon=inline-start]` mitigation: applies `ps-1.5` and `data-icon-start="true"`.
    #[props(default)]
    pub icon_start: bool,
    /// Blitz `has-data-[icon=inline-end]` mitigation: applies `pe-1.5` and `data-icon-end="true"`.
    #[props(default)]
    pub icon_end: bool,
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<span>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Badge contents.
    #[props(default)]
    pub children: Element,
}

/// Displays a badge or a component that looks like a badge.
#[component]
pub fn Badge(props: BadgeProps) -> Element {
    let merged_class = badge_class(
        props.variant,
        props.icon_start,
        props.icon_end,
        props.class.as_deref(),
    );

    let mut base = vec![
        Attribute::new("data-slot", "badge", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    if props.icon_start {
        base.push(Attribute::new("data-icon-start", "true", None, false));
    }
    if props.icon_end {
        base.push(Attribute::new("data-icon-end", "true", None, false));
    }

    let merged = merge_props(base, props.attributes);
    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_variants_include_base_and_variant_classes() {
        for variant in [
            BadgeVariant::Default,
            BadgeVariant::Secondary,
            BadgeVariant::Destructive,
            BadgeVariant::Outline,
            BadgeVariant::Ghost,
            BadgeVariant::Link,
        ] {
            let classes = badge_variants(variant, None);
            let tokens: Vec<&str> = classes.split_whitespace().collect();
            assert!(
                tokens.contains(&"inline-flex"),
                "missing base class: {classes}"
            );
            for expected in variant.variant_class().split_whitespace() {
                assert!(
                    tokens.contains(&expected),
                    "missing variant token `{expected}` for {variant:?}: {classes}"
                );
            }
        }
    }

    #[test]
    fn badge_mitigation_and_caller_override_classes() {
        let with_icons = badge_class(BadgeVariant::Outline, true, true, None);
        let tokens: Vec<&str> = with_icons.split_whitespace().collect();
        assert!(tokens.contains(&"ps-1.5"), "got: {with_icons}");
        assert!(tokens.contains(&"pe-1.5"), "got: {with_icons}");

        let overridden = badge_class(BadgeVariant::Outline, true, false, Some("ps-3"));
        let tokens: Vec<&str> = overridden.split_whitespace().collect();
        assert!(tokens.contains(&"ps-3"), "got: {overridden}");
        assert!(
            !tokens.contains(&"ps-1.5"),
            "caller ps-3 should win: {overridden}"
        );
    }
}
