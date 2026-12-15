//! HoverCard components wrapping `monoxus::hover_card`.

use dioxus::prelude::*;
use monoxus::foundation::compose::{FloatingContentChildProps, merge_props};
use monoxus::foundation::overlay::{
    DismissBehavior, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
use monoxus::foundation::shared::{
    EscapeKeyDownEvent, InteractOutsideEvent, PointerDownOutsideEvent,
};

/// Preferred placement side for [`HoverCardContent`].
pub type HoverCardSide = PlacementSide;

/// Preferred placement alignment for [`HoverCardContent`].
pub type HoverCardAlign = PlacementAlign;

const HOVER_CARD_CONTENT_CLASS: &str = "cn-hover-card-content z-50 origin-(--radix-hover-card-content-transform-origin) outline-hidden";

fn hover_card_content_class(class: Option<&str>) -> String {
    crate::utils::cn2(HOVER_CARD_CONTENT_CLASS, class)
}

/// Properties for [`HoverCard`].
#[derive(Clone, PartialEq, Props)]
pub struct HoverCardProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default = 700)]
    pub open_delay: u64,
    #[props(default = 300)]
    pub close_delay: u64,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = true)]
    pub ignore_non_keyboard_focus: bool,
    #[props(default)]
    pub children: Element,
}

/// Root provider for a hover-triggered preview card, wrapping `monoxus::hover_card::HoverCardRoot`.
#[component]
pub fn HoverCard(props: HoverCardProps) -> Element {
    rsx! {
        monoxus::hover_card::HoverCardRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            open_delay: props.open_delay,
            close_delay: props.close_delay,
            disabled: props.disabled,
            ignore_non_keyboard_focus: props.ignore_non_keyboard_focus,
            {props.children}
        }
    }
}

/// Properties for [`HoverCardTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct HoverCardTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub target: Option<String>,
    #[props(default, into)]
    pub rel: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Trigger link/element that opens the enclosing [`HoverCard`] on hover or focus.
#[component]
pub fn HoverCardTrigger(props: HoverCardTriggerProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "hover-card-trigger",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::hover_card::HoverCardTrigger {
            id: props.id,
            class: merged_class,
            style: props.style,
            href: props.href,
            target: props.target,
            rel: props.rel,
            disabled: props.disabled,
            on_click: props.on_click,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`HoverCardContent`].
#[derive(Clone, PartialEq, Props)]
pub struct HoverCardContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = HoverCardSide::Bottom)]
    pub side: HoverCardSide,
    #[props(default = 4.0)]
    pub side_offset: f32,
    #[props(default = HoverCardAlign::Center)]
    pub align: HoverCardAlign,
    #[props(default = 0.0)]
    pub align_offset: f32,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default = 0.0)]
    pub collision_padding: f32,
    #[props(default = 0.0)]
    pub arrow_padding: f32,
    #[props(default)]
    pub sticky: StickyStrategy,
    #[props(default = false)]
    pub hide_when_detached: bool,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub escape_key_down_behavior: DismissBehavior,
    #[props(default)]
    pub interact_outside_behavior: DismissBehavior,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    #[props(default = false)]
    pub portal_disabled: bool,
    #[props(default)]
    pub child: Option<Callback<FloatingContentChildProps, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Portaled floating surface for [`HoverCard`].
#[component]
pub fn HoverCardContent(props: HoverCardContentProps) -> Element {
    let merged_class = hover_card_content_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "hover-card-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::hover_card::HoverCardPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::hover_card::HoverCardContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                side: props.side,
                side_offset: props.side_offset,
                align: props.align,
                align_offset: props.align_offset,
                avoid_collisions: props.avoid_collisions,
                collision_boundary: props.collision_boundary,
                collision_padding: props.collision_padding,
                arrow_padding: props.arrow_padding,
                sticky: props.sticky,
                hide_when_detached: props.hide_when_detached,
                custom_anchor: props.custom_anchor,
                escape_key_down_behavior: props.escape_key_down_behavior,
                interact_outside_behavior: props.interact_outside_behavior,
                on_escape_key_down: props.on_escape_key_down,
                on_pointer_down_outside: props.on_pointer_down_outside,
                on_interact_outside: props.on_interact_outside,
                child: props.child,
                attributes: attributes,
                {props.children}
            }
        }
    }
}

pub use self::{
    HoverCard as Root,
    HoverCardProps as RootProps,
    HoverCardTrigger as Trigger,
    HoverCardTriggerProps as TriggerProps,
    HoverCardContent as Content,
    HoverCardContentProps as ContentProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_card_content_class_merges_base_and_custom_tokens() {
        let merged = hover_card_content_class(Some("tracking-wide"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        assert!(tokens.contains(&"z-50"), "missing `z-50` in: {merged}");
        assert!(
            tokens.contains(&"outline-hidden"),
            "missing `outline-hidden` in: {merged}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing `tracking-wide` in: {merged}"
        );
    }

    #[test]
    fn hover_card_mounts_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                HoverCard {
                    default_open: true,
                    HoverCardTrigger { "@dioxus" }
                    HoverCardContent { "Dioxus UI framework" }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
