//! Avatar component family (`Avatar`, `AvatarImage`, `AvatarFallback`,
//! `AvatarBadge`, `AvatarGroup`, `AvatarGroupCount`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::avatar::AvatarImageLoadingStatus;

const AVATAR_BASE_CLASS: &str = "cn-avatar group/avatar relative flex shrink-0 select-none after:absolute after:inset-0 after:border after:border-border after:mix-blend-darken dark:after:mix-blend-lighten";
const AVATAR_IMAGE_BASE_CLASS: &str = "cn-avatar-image aspect-square size-full object-cover";
const AVATAR_FALLBACK_BASE_CLASS: &str = "cn-avatar-fallback flex size-full items-center justify-center text-sm group-data-[size=sm]/avatar:text-xs";
const AVATAR_BADGE_BASE_CLASS: &str = "cn-avatar-badge absolute end-0 bottom-0 z-10 inline-flex items-center justify-center rounded-full bg-blend-color ring-2 select-none group-data-[size=sm]/avatar:size-2 group-data-[size=sm]/avatar:[&>svg]:hidden group-data-[size=default]/avatar:size-2.5 group-data-[size=default]/avatar:[&>svg]:size-2 group-data-[size=lg]/avatar:size-3 group-data-[size=lg]/avatar:[&>svg]:size-2";
const AVATAR_GROUP_BASE_CLASS: &str = "cn-avatar-group group/avatar-group flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background";
const AVATAR_GROUP_COUNT_BASE_CLASS: &str = "cn-avatar-group-count relative flex shrink-0 items-center justify-center ring-2 ring-background";

pub use shadcn_core::variants::AvatarSize;

#[derive(Clone, Copy)]
struct AvatarStyleContext {
    size: Signal<AvatarSize>,
}

#[must_use]
fn avatar_group_count_class(size: Option<AvatarSize>, class: Option<&str>) -> String {
    crate::utils::cn([
        AVATAR_GROUP_COUNT_BASE_CLASS,
        size.map(AvatarSize::group_count_fallback_class)
            .unwrap_or(""),
        class.unwrap_or(""),
    ])
}

/// Properties for [`Avatar`].
#[derive(Clone, PartialEq, Props)]
pub struct AvatarProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub size: AvatarSize,
    #[props(default)]
    pub loading_status: Option<AvatarImageLoadingStatus>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Styled avatar root container wrapping `monoxus::avatar::AvatarRoot`.
#[component]
pub fn Avatar(props: AvatarProps) -> Element {
    let mut size_sig = use_signal(|| props.size);
    if *size_sig.peek() != props.size {
        size_sig.set(props.size);
    }
    use_context_provider(|| AvatarStyleContext { size: size_sig });

    let merged_class = crate::utils::cn2(AVATAR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "avatar", None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::avatar::AvatarRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            loading_status: props.loading_status,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`AvatarImage`].
#[derive(Clone, PartialEq, Props)]
pub struct AvatarImageProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub src: Option<String>,
    #[props(default, into)]
    pub alt: Option<String>,
    #[props(default, into)]
    pub crossorigin: Option<String>,
    #[props(default, into)]
    pub referrerpolicy: Option<String>,
    #[props(default)]
    pub on_loading_status_change: Option<EventHandler<AvatarImageLoadingStatus>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Styled avatar image wrapping `monoxus::avatar::AvatarImage`.
#[component]
pub fn AvatarImage(props: AvatarImageProps) -> Element {
    let merged_class = crate::utils::cn2(AVATAR_IMAGE_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "avatar-image", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::avatar::AvatarImage {
            id: props.id,
            class: merged_class,
            style: props.style,
            src: props.src,
            alt: props.alt,
            crossorigin: props.crossorigin,
            referrerpolicy: props.referrerpolicy,
            on_loading_status_change: props.on_loading_status_change,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`AvatarFallback`].
#[derive(Clone, PartialEq, Props)]
pub struct AvatarFallbackProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub delay_ms: Option<u64>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Styled avatar fallback wrapping `monoxus::avatar::AvatarFallback`.
#[component]
pub fn AvatarFallback(props: AvatarFallbackProps) -> Element {
    let avatar_size = try_use_context::<AvatarStyleContext>()
        .map(|ctx| *ctx.size.read())
        .unwrap_or(AvatarSize::Default);
    let size_text_class = match avatar_size {
        AvatarSize::Sm => "text-xs",
        AvatarSize::Default | AvatarSize::Lg => "",
    };
    let merged_class = crate::utils::cn([
        AVATAR_FALLBACK_BASE_CLASS,
        size_text_class,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "avatar-fallback", None, false),
            Attribute::new("data-size", avatar_size.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::avatar::AvatarFallback {
            id: props.id,
            class: merged_class,
            style: props.style,
            delay_ms: props.delay_ms,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`AvatarBadge`].
#[derive(Clone, PartialEq, Props)]
pub struct AvatarBadgeProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Small status badge anchored to the bottom-right corner of an [`Avatar`].
#[component]
pub fn AvatarBadge(props: AvatarBadgeProps) -> Element {
    let avatar_size = try_use_context::<AvatarStyleContext>()
        .map(|ctx| *ctx.size.read())
        .unwrap_or(AvatarSize::Default);
    let badge_size_class = match avatar_size {
        AvatarSize::Sm => "size-2",
        AvatarSize::Default => "size-2.5",
        AvatarSize::Lg => "size-3",
    };
    let class = crate::utils::cn([
        AVATAR_BADGE_BASE_CLASS,
        badge_size_class,
        props.class.as_deref().unwrap_or_default(),
    ]);

    rsx! {
        span {
            "data-slot": "avatar-badge",
            "data-size": avatar_size.as_str(),
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`AvatarGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct AvatarGroupProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Overlapping horizontal stack of [`Avatar`] elements.
#[component]
pub fn AvatarGroup(props: AvatarGroupProps) -> Element {
    let class = crate::utils::cn2(AVATAR_GROUP_BASE_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "avatar-group",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`AvatarGroupCount`].
#[derive(Clone, PartialEq, Props)]
pub struct AvatarGroupCountProps {
    /// Optional explicit size fallback for Blitz Native where `:has()` is
    /// disabled (`DEC-B2-05`).
    #[props(default)]
    pub size: Option<AvatarSize>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Overflow counter pill rendered inside an [`AvatarGroup`].
#[component]
pub fn AvatarGroupCount(props: AvatarGroupCountProps) -> Element {
    let class = avatar_group_count_class(props.size, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "avatar-group-count",
            "data-size": props.size.map(AvatarSize::as_str),
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

pub use self::{
    Avatar as Root,
    AvatarProps as RootProps,
    AvatarImage as Image,
    AvatarImageProps as ImageProps,
    AvatarFallback as Fallback,
    AvatarFallbackProps as FallbackProps,
    AvatarBadge as Badge,
    AvatarBadgeProps as BadgeProps,
    AvatarGroup as Group,
    AvatarGroupProps as GroupProps,
    AvatarGroupCount as GroupCount,
    AvatarGroupCountProps as GroupCountProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_size_as_str_and_group_count_blitz_fallback() {
        assert_eq!(AvatarSize::default(), AvatarSize::Default);
        assert_eq!(AvatarSize::Default.as_str(), "default");
        assert_eq!(AvatarSize::Sm.as_str(), "sm");
        assert_eq!(AvatarSize::Lg.as_str(), "lg");

        let lg_classes = avatar_group_count_class(Some(AvatarSize::Lg), Some("tracking-wide"));
        let lg_tokens: Vec<&str> = lg_classes.split_whitespace().collect();
        assert!(lg_tokens.contains(&"size-10"), "got: {lg_classes}");
        assert!(lg_tokens.contains(&"[&>svg]:size-5"), "got: {lg_classes}");
        assert!(lg_tokens.contains(&"tracking-wide"), "got: {lg_classes}");

        let sm_classes = avatar_group_count_class(Some(AvatarSize::Sm), None);
        let sm_tokens: Vec<&str> = sm_classes.split_whitespace().collect();
        assert!(sm_tokens.contains(&"size-6"), "got: {sm_classes}");
        assert!(sm_tokens.contains(&"[&>svg]:size-3"), "got: {sm_classes}");
    }

    #[test]
    fn avatar_emits_data_slot_and_size_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Avatar {
                        size: AvatarSize::Lg,
                        class: "tracking-wide",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = captured.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! { span { ..attrs } }
                        }),
                    }
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs.iter().any(|(k, v)| k == "data-slot" && v == "avatar"),
            "expected data-slot=avatar, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "data-size" && v == "lg"),
            "expected data-size=lg, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"group/avatar"),
            "missing `group/avatar` in: {class_val}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing custom token `tracking-wide` in: {class_val}"
        );
    }

    #[test]
    fn avatar_family_mounts_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                AvatarGroup {
                    Avatar {
                        size: AvatarSize::Sm,
                        AvatarImage { src: "https://example.com/a.png", alt: "User A" }
                        AvatarFallback { "UA" }
                        AvatarBadge {}
                    }
                    AvatarGroupCount { size: Some(AvatarSize::Sm), "+3" }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
