//! Tooltip components wrapping `monoxus::tooltip`.

use dioxus::prelude::*;
use monoxus::foundation::compose::{FloatingContentChildProps, merge_props};
use monoxus::foundation::overlay::{
    DismissBehavior, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
use monoxus::foundation::shared::{
    EscapeKeyDownEvent, InteractOutsideEvent, PointerDownOutsideEvent,
};

/// Preferred placement side for [`TooltipContent`].
pub type TooltipSide = PlacementSide;

/// Preferred placement alignment for [`TooltipContent`].
pub type TooltipAlign = PlacementAlign;

const TOOLTIP_CONTENT_CLASS: &str = "cn-tooltip-content z-50 w-fit max-w-xs origin-(--radix-tooltip-content-transform-origin) bg-foreground text-background";
const TOOLTIP_ARROW_CLASS: &str =
    "cn-tooltip-arrow z-50 translate-y-[calc(-50%_-_2px)] bg-foreground fill-foreground";

fn tooltip_content_class(class: Option<&str>) -> String {
    crate::utils::cn2(TOOLTIP_CONTENT_CLASS, class)
}

/// Properties for [`TooltipProvider`].
#[derive(Clone, PartialEq, Props)]
pub struct TooltipProviderProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = 0)]
    pub delay_duration: u64,
    #[props(default = 300)]
    pub skip_delay_duration: u64,
    #[props(default = false)]
    pub disable_hoverable_content: bool,
    #[props(default = true)]
    pub close_on_trigger_click: bool,
    #[props(default = true)]
    pub ignore_non_keyboard_focus: bool,
    #[props(default)]
    pub children: Element,
}

/// Shared delay provider for tooltips, defaulting `delay_duration` to `0` ms.
#[component]
pub fn TooltipProvider(props: TooltipProviderProps) -> Element {
    rsx! {
        monoxus::tooltip::TooltipProvider {
            id: props.id,
            delay_duration: props.delay_duration,
            skip_delay_duration: props.skip_delay_duration,
            disable_hoverable_content: props.disable_hoverable_content,
            close_on_trigger_click: props.close_on_trigger_click,
            ignore_non_keyboard_focus: props.ignore_non_keyboard_focus,
            {props.children}
        }
    }
}

/// Properties for [`Tooltip`].
#[derive(Clone, PartialEq, Props)]
pub struct TooltipProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub delay_duration: Option<u64>,
    #[props(default)]
    pub skip_delay_duration: Option<u64>,
    #[props(default)]
    pub disable_hoverable_content: Option<bool>,
    #[props(default)]
    pub close_on_trigger_click: Option<bool>,
    #[props(default)]
    pub ignore_non_keyboard_focus: Option<bool>,
    #[props(default)]
    pub children: Element,
}

/// Root provider for a single tooltip, wrapping `monoxus::tooltip::TooltipRoot`.
#[component]
pub fn Tooltip(props: TooltipProps) -> Element {
    rsx! {
        monoxus::tooltip::TooltipRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            disabled: props.disabled,
            on_open_change: props.on_open_change,
            delay_duration: props.delay_duration,
            skip_delay_duration: props.skip_delay_duration,
            disable_hoverable_content: props.disable_hoverable_content,
            close_on_trigger_click: props.close_on_trigger_click,
            ignore_non_keyboard_focus: props.ignore_non_keyboard_focus,
            {props.children}
        }
    }
}

/// Properties for [`TooltipTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct TooltipTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Trigger element that reveals the enclosing [`Tooltip`] on hover or focus.
#[component]
pub fn TooltipTrigger(props: TooltipTriggerProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "tooltip-trigger", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::tooltip::TooltipTrigger {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`TooltipContent`].
#[derive(Clone, PartialEq, Props)]
pub struct TooltipContentProps {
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
    #[props(default = false)]
    pub hidden: bool,
    #[props(default = TooltipSide::Top)]
    pub side: TooltipSide,
    #[props(default = 0.0)]
    pub side_offset: f32,
    #[props(default = TooltipAlign::Center)]
    pub align: TooltipAlign,
    #[props(default = 0.0)]
    pub align_offset: f32,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default = 0.0)]
    pub collision_padding: f32,
    #[props(default = 4.0)]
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
    #[props(default, into)]
    pub aria_label: Option<String>,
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

/// Portaled floating surface and arrow for [`Tooltip`].
#[component]
pub fn TooltipContent(props: TooltipContentProps) -> Element {
    let merged_class = tooltip_content_class(props.class.as_deref());
    let arrow_class = crate::utils::cn2(TOOLTIP_ARROW_CLASS, None);
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "tooltip-content", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::tooltip::TooltipPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            monoxus::tooltip::TooltipContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                hidden: props.hidden,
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
                aria_label: props.aria_label,
                child: props.child,
                attributes: attributes,
                {props.children}
                monoxus::tooltip::TooltipArrow {
                    class: arrow_class,
                }
            }
        }
    }
}

pub use self::{
    TooltipProvider as Provider,
    TooltipProviderProps as ProviderProps,
    Tooltip as Root,
    TooltipProps as RootProps,
    TooltipTrigger as Trigger,
    TooltipTriggerProps as TriggerProps,
    TooltipContent as Content,
    TooltipContentProps as ContentProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_content_class_merges_base_and_custom_tokens() {
        let merged = tooltip_content_class(Some("tracking-wide"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        assert!(tokens.contains(&"z-50"), "missing `z-50` in: {merged}");
        assert!(tokens.contains(&"w-fit"), "missing `w-fit` in: {merged}");
        assert!(
            tokens.contains(&"bg-foreground"),
            "missing `bg-foreground` in: {merged}"
        );
        assert!(
            tokens.contains(&"text-background"),
            "missing `text-background` in: {merged}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing `tracking-wide` in: {merged}"
        );
    }

    #[test]
    fn tooltip_provider_and_content_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                TooltipProvider {
                    Tooltip {
                        default_open: true,
                        TooltipTrigger { "Hover me" }
                        TooltipContent { "Add to library" }
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
