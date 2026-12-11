#![forbid(unsafe_code)]

//! Item component family (`ItemGroup`, `ItemSeparator`, `Item`, `ItemMedia`,
//! `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemHeader`,
//! `ItemFooter`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::utils::cn;

const ITEM_GROUP_BASE_CLASS: &str = "cn-item-group group/item-group flex w-full flex-col";
const ITEM_SEPARATOR_BASE_CLASS: &str = "cn-item-separator";
const ITEM_BASE_CLASS: &str = "cn-item group/item flex w-full flex-wrap items-center transition-colors duration-100 outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 [a]:transition-colors";
const ITEM_MEDIA_BASE_CLASS: &str =
    "cn-item-media flex shrink-0 items-center justify-center [&_svg]:pointer-events-none";
const ITEM_CONTENT_BASE_CLASS: &str =
    "cn-item-content flex flex-1 flex-col [&+[data-slot=item-content]]:flex-none";
const ITEM_TITLE_BASE_CLASS: &str = "cn-item-title line-clamp-1 flex w-fit items-center";
const ITEM_DESCRIPTION_BASE_CLASS: &str = "cn-item-description line-clamp-2 font-normal [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary";
const ITEM_ACTIONS_BASE_CLASS: &str = "cn-item-actions flex items-center";
const ITEM_HEADER_BASE_CLASS: &str = "cn-item-header flex basis-full items-center justify-between";
const ITEM_FOOTER_BASE_CLASS: &str = "cn-item-footer flex basis-full items-center justify-between";

/// Visual style variants for [`Item`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}

impl ItemVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Muted => "muted",
        }
    }

    /// Returns the `.cn-*` variant marker class.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-item-variant-default",
            Self::Outline => "cn-item-variant-outline",
            Self::Muted => "cn-item-variant-muted",
        }
    }
}

/// Density size variants for [`Item`] and [`ItemGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
    Xs,
}

impl ItemSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }

    /// Returns the `.cn-*` size marker class.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-item-size-default",
            Self::Sm => "cn-item-size-sm",
            Self::Xs => "cn-item-size-xs",
        }
    }
}

/// Computes the merged Tailwind class list for [`Item`].
#[must_use]
pub fn item_variants(variant: ItemVariant, size: ItemSize, class: Option<&str>) -> String {
    cn([
        ITEM_BASE_CLASS,
        variant.cn_class(),
        size.cn_class(),
        class.unwrap_or_default(),
    ])
}

/// Visual variants for [`ItemMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemMediaVariant {
    #[default]
    Default,
    Icon,
    Image,
}

impl ItemMediaVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
            Self::Image => "image",
        }
    }

    /// Returns the `.cn-*` variant marker class.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-item-media-variant-default",
            Self::Icon => "cn-item-media-variant-icon",
            Self::Image => "cn-item-media-variant-image",
        }
    }
}

/// Computes the merged Tailwind class list for [`ItemMedia`].
#[must_use]
pub fn item_media_variants(variant: ItemMediaVariant, class: Option<&str>) -> String {
    cn([
        ITEM_MEDIA_BASE_CLASS,
        variant.cn_class(),
        class.unwrap_or_default(),
    ])
}

fn item_group_class(size: Option<ItemSize>, class: Option<&str>) -> String {
    let gap = match size {
        Some(ItemSize::Default) => "gap-4",
        Some(ItemSize::Sm) => "gap-2.5",
        Some(ItemSize::Xs) => "gap-2",
        None => "",
    };
    cn([ITEM_GROUP_BASE_CLASS, gap, class.unwrap_or_default()])
}

fn item_media_class(
    variant: ItemMediaVariant,
    has_description: bool,
    class: Option<&str>,
) -> String {
    let base = item_media_variants(variant, None);
    cn([
        base.as_str(),
        if has_description {
            "translate-y-0.5 self-start"
        } else {
            ""
        },
        class.unwrap_or_default(),
    ])
}

/// Properties for [`ItemGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemGroupProps {
    /// Blitz `has-data-[size=sm|xs]` mitigation: applies explicit group gap for the child size.
    #[props(default)]
    pub size: Option<ItemSize>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// List items.
    #[props(default)]
    pub children: Element,
}

/// Vertical list container (`role="list"`) for [`Item`] elements.
#[component]
pub fn ItemGroup(props: ItemGroupProps) -> Element {
    let merged_class = item_group_class(props.size, props.class.as_deref());
    let mut base = vec![
        Attribute::new("role", "list", None, false),
        Attribute::new("data-slot", "item-group", None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    if let Some(size) = props.size {
        base.push(Attribute::new("data-size", size.as_str(), None, false));
    }
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ItemSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemSeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = SeparatorOrientation::Horizontal)]
    pub orientation: SeparatorOrientation,
    #[props(default = true)]
    pub decorative: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Horizontal divider between [`Item`] entries inside an [`ItemGroup`].
#[component]
pub fn ItemSeparator(props: ItemSeparatorProps) -> Element {
    let merged_class = cn([
        ITEM_SEPARATOR_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "item-separator", None, false)],
        props.attributes,
    );

    rsx! {
        Separator {
            id: props.id,
            class: merged_class,
            style: props.style,
            orientation: props.orientation,
            decorative: props.decorative,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`Item`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemProps {
    /// Visual style variant.
    #[props(default)]
    pub variant: ItemVariant,
    /// Density size variant.
    #[props(default)]
    pub size: ItemSize,
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<div>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item contents.
    #[props(default)]
    pub children: Element,
}

/// Flexible list-row item container supporting media, content, actions, header, and footer slots.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let merged_class = item_variants(props.variant, props.size, props.class.as_deref());
    let base = vec![
        Attribute::new("data-slot", "item", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
        Attribute::new("data-size", props.size.as_str(), None, false),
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

/// Properties for [`ItemMedia`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemMediaProps {
    /// Media presentation variant.
    #[props(default)]
    pub variant: ItemMediaVariant,
    /// Blitz `group-has-data-[slot=item-description]/item` mitigation: applies
    /// `translate-y-0.5 self-start`.
    #[props(default = false)]
    pub has_description: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Media contents (icon, avatar, or thumbnail image).
    #[props(default)]
    pub children: Element,
}

/// Leading media slot inside an [`Item`].
#[component]
pub fn ItemMedia(props: ItemMediaProps) -> Element {
    let merged_class =
        item_media_class(props.variant, props.has_description, props.class.as_deref());
    let base = vec![
        Attribute::new("data-slot", "item-media", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ItemContent`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemContentProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Primary text column inside an [`Item`].
#[component]
pub fn ItemContent(props: ItemContentProps) -> Element {
    let merged_class = cn([
        ITEM_CONTENT_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "item-content", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ItemTitle`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemTitleProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Single-line title inside an [`ItemContent`].
#[component]
pub fn ItemTitle(props: ItemTitleProps) -> Element {
    let merged_class = cn([
        ITEM_TITLE_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "item-title", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ItemDescription`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemDescriptionProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Clamped secondary description paragraph inside an [`ItemContent`].
#[component]
pub fn ItemDescription(props: ItemDescriptionProps) -> Element {
    let merged_class = cn([
        ITEM_DESCRIPTION_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "item-description", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        p {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ItemActions`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemActionsProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Trailing actions container inside an [`Item`].
#[component]
pub fn ItemActions(props: ItemActionsProps) -> Element {
    let merged_class = cn([
        ITEM_ACTIONS_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "item-actions", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ItemHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemHeaderProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Full-width header row inside an [`Item`].
#[component]
pub fn ItemHeader(props: ItemHeaderProps) -> Element {
    let merged_class = cn([
        ITEM_HEADER_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "item-header", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`ItemFooter`].
#[derive(Clone, PartialEq, Props)]
pub struct ItemFooterProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Full-width footer row inside an [`Item`].
#[component]
pub fn ItemFooter(props: ItemFooterProps) -> Element {
    let merged_class = cn([
        ITEM_FOOTER_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "item-footer", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_variants_and_media_helpers() {
        assert_eq!(ItemVariant::default(), ItemVariant::Default);
        assert_eq!(ItemSize::default(), ItemSize::Default);
        assert_eq!(ItemMediaVariant::default(), ItemMediaVariant::Default);

        assert_eq!(ItemVariant::Outline.as_str(), "outline");
        assert_eq!(ItemVariant::Muted.as_str(), "muted");
        assert_eq!(ItemSize::Sm.as_str(), "sm");
        assert_eq!(ItemSize::Xs.as_str(), "xs");
        assert_eq!(ItemMediaVariant::Icon.as_str(), "icon");
        assert_eq!(ItemMediaVariant::Image.as_str(), "image");

        let classes = item_variants(ItemVariant::Outline, ItemSize::Sm, Some("tracking-wide"));
        let tokens: Vec<&str> = classes.split_whitespace().collect();
        assert!(tokens.contains(&"flex"), "got: {classes}");
        assert!(tokens.contains(&"flex-wrap"), "got: {classes}");
        assert!(tokens.contains(&"tracking-wide"), "got: {classes}");

        let media = item_media_class(ItemMediaVariant::Image, true, None);
        let media_tokens: Vec<&str> = media.split_whitespace().collect();
        assert!(media_tokens.contains(&"shrink-0"), "got: {media}");
        assert!(media_tokens.contains(&"self-start"), "got: {media}");
        assert!(media_tokens.contains(&"translate-y-0.5"), "got: {media}");

        let group_xs = item_group_class(Some(ItemSize::Xs), None);
        assert!(
            group_xs.split_whitespace().any(|t| t == "gap-2"),
            "got: {group_xs}"
        );
    }

    #[test]
    fn item_polymorphic_child_receives_variant_and_size_attrs() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Item {
                        variant: ItemVariant::Muted,
                        size: ItemSize::Xs,
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = captured.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! { a { ..attrs } }
                        }),
                    }
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs.iter().any(|(k, v)| k == "data-slot" && v == "item"),
            "got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-variant" && v == "muted"),
            "got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "data-size" && v == "xs"),
            "got: {attrs:?}"
        );
    }
}
