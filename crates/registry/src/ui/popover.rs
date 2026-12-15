//! Popover overlay components wrapping `monoxus::popover`.

use dioxus::prelude::*;
use monoxus::foundation::compose::{FloatingContentChildProps, merge_props};
use monoxus::foundation::overlay::{
    DismissBehavior, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
pub use monoxus::popover::PopoverScrollLockPolicy;
use monoxus::popover::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent,
    PointerDownOutsideEvent,
};

/// Preferred placement side for [`PopoverContent`].
pub type PopoverSide = PlacementSide;

/// Preferred placement alignment for [`PopoverContent`].
pub type PopoverAlign = PlacementAlign;

const POPOVER_CONTENT_CLASS: &str =
    "cn-popover-content z-50 w-72 origin-(--radix-popover-content-transform-origin) outline-hidden";
const POPOVER_HEADER_CLASS: &str = "cn-popover-header";
const POPOVER_TITLE_CLASS: &str = "cn-popover-title";
const POPOVER_DESCRIPTION_CLASS: &str = "cn-popover-description";

fn popover_content_class(class: Option<&str>) -> String {
    crate::utils::cn2(POPOVER_CONTENT_CLASS, class)
}

/// Properties for [`Popover`].
#[derive(Clone, PartialEq, Props)]
pub struct PopoverProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub modal: Option<bool>,
    #[props(default)]
    pub children: Element,
}

/// Root provider for a floating popover, wrapping `monoxus::popover::PopoverRoot`.
#[component]
pub fn Popover(props: PopoverProps) -> Element {
    rsx! {
        monoxus::popover::PopoverRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            modal: props.modal,
            {props.children}
        }
    }
}

/// Properties for [`PopoverTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct PopoverTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Button that toggles the enclosing [`Popover`].
#[component]
pub fn PopoverTrigger(props: PopoverTriggerProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "popover-trigger", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::popover::PopoverTrigger {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`PopoverContent`].
#[derive(Clone, PartialEq, Props)]
pub struct PopoverContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub role: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub side: Option<PopoverSide>,
    #[props(default = PopoverAlign::Center)]
    pub align: PopoverAlign,
    #[props(default = 4.0)]
    pub side_offset: f32,
    #[props(default)]
    pub align_offset: Option<f32>,
    #[props(default)]
    pub avoid_collisions: Option<bool>,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default)]
    pub collision_padding: Option<f32>,
    #[props(default)]
    pub arrow_padding: Option<f32>,
    #[props(default)]
    pub sticky: Option<StickyStrategy>,
    #[props(default)]
    pub hide_when_detached: Option<bool>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default)]
    pub escape_key_down_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub interact_outside_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub scroll_lock: Option<PopoverScrollLockPolicy>,
    #[props(default)]
    pub prevent_body_pointer_events: Option<bool>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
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

/// Portaled floating surface for [`Popover`].
#[component]
pub fn PopoverContent(props: PopoverContentProps) -> Element {
    let merged_class = popover_content_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "popover-content", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::popover::PopoverPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::popover::PopoverContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                role: props.role,
                aria_labelledby: props.aria_labelledby,
                aria_describedby: props.aria_describedby,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                side: props.side,
                align: Some(props.align),
                side_offset: Some(props.side_offset),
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
                scroll_lock: props.scroll_lock,
                prevent_body_pointer_events: props.prevent_body_pointer_events,
                on_open_auto_focus: props.on_open_auto_focus,
                on_close_auto_focus: props.on_close_auto_focus,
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

/// Properties for [`PopoverAnchor`].
#[derive(Clone, PartialEq, Props)]
pub struct PopoverAnchorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Optional positioning anchor element for [`PopoverContent`].
#[component]
pub fn PopoverAnchor(props: PopoverAnchorProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "popover-anchor", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::popover::PopoverAnchor {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`PopoverHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct PopoverHeaderProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Header container inside [`PopoverContent`].
#[component]
pub fn PopoverHeader(props: PopoverHeaderProps) -> Element {
    let merged_class = crate::utils::cn2(POPOVER_HEADER_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "popover-header",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`PopoverTitle`].
#[derive(Clone, PartialEq, Props)]
pub struct PopoverTitleProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Title element inside [`PopoverHeader`].
#[component]
pub fn PopoverTitle(props: PopoverTitleProps) -> Element {
    let merged_class = crate::utils::cn2(POPOVER_TITLE_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "popover-title",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`PopoverDescription`].
#[derive(Clone, PartialEq, Props)]
pub struct PopoverDescriptionProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Supporting description text inside [`PopoverHeader`].
#[component]
pub fn PopoverDescription(props: PopoverDescriptionProps) -> Element {
    let merged_class = crate::utils::cn2(POPOVER_DESCRIPTION_CLASS, props.class.as_deref());

    rsx! {
        p {
            "data-slot": "popover-description",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

pub use self::{
    Popover as Root,
    PopoverProps as RootProps,
    PopoverTrigger as Trigger,
    PopoverTriggerProps as TriggerProps,
    PopoverContent as Content,
    PopoverContentProps as ContentProps,
    PopoverAnchor as Anchor,
    PopoverAnchorProps as AnchorProps,
    PopoverHeader as Header,
    PopoverHeaderProps as HeaderProps,
    PopoverTitle as Title,
    PopoverTitleProps as TitleProps,
    PopoverDescription as Description,
    PopoverDescriptionProps as DescriptionProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popover_content_class_merges_base_and_custom_tokens() {
        let merged = popover_content_class(Some("tracking-wide"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        assert!(tokens.contains(&"z-50"), "missing `z-50` in: {merged}");
        assert!(tokens.contains(&"w-72"), "missing `w-72` in: {merged}");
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
    fn popover_mounts_with_trigger_and_content_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Popover {
                    default_open: true,
                    PopoverAnchor { "Anchor" }
                    PopoverTrigger { "Open" }
                    PopoverContent {
                        scroll_lock: Some(PopoverScrollLockPolicy::enabled()),
                        prevent_body_pointer_events: Some(false),
                        PopoverHeader {
                            PopoverTitle { "Dimensions" }
                            PopoverDescription { "Set the dimensions for the layer." }
                        }
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
