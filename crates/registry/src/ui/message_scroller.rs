//! Styled message scroller components backed by `shadcn-dioxus-primitives::message_scroller`.

use dioxus::prelude::*;
use shadcn_dioxus_primitives::merge_props;

pub use shadcn_dioxus_primitives::message_scroller::{
    ButtonDirection, DefaultScrollPosition, MessageScrollerHandle, MessageScrollerMode,
    MessageScrollerScrollable, MessageScrollerVisibilityState, ScrollAlign, ScrollBehavior,
    ScrollOptions, use_message_scroller, use_message_scroller_scrollable,
    use_message_scroller_visibility,
};

use crate::icons::ArrowDown;
use crate::ui::button::{Button as UiButton, ButtonSize, ButtonVariant, button_variants};
use crate::utils::cn2;

const MESSAGE_SCROLLER_CLASS: &str = "cn-message-scroller group/message-scroller relative flex size-full min-h-0 flex-col overflow-hidden";
const MESSAGE_SCROLLER_VIEWPORT_CLASS: &str = "cn-message-scroller-viewport size-full min-h-0 min-w-0 scrollbar-thin scrollbar-gutter-stable overflow-y-auto overscroll-contain contain-content data-autoscrolling:scrollbar-thumb-transparent data-autoscrolling:scrollbar-track-transparent data-pending-scroll:invisible";
const MESSAGE_SCROLLER_CONTENT_CLASS: &str =
    "cn-message-scroller-content flex h-max min-h-full flex-col";
const MESSAGE_SCROLLER_ITEM_CLASS: &str = "cn-message-scroller-item min-w-0 shrink-0 [contain-intrinsic-size:auto_10rem] [content-visibility:auto]";
const MESSAGE_SCROLLER_BUTTON_CLASS: &str = "cn-message-scroller-button absolute start-1/2 -translate-x-1/2 border-border bg-background text-foreground transition-[translate,scale,opacity] duration-200 hover:bg-muted hover:text-foreground data-[active=false]:pointer-events-none data-[active=false]:scale-95 data-[active=false]:opacity-0 data-[active=false]:duration-400 data-[active=false]:ease-[cubic-bezier(0.7,0,0.84,0)] data-[active=true]:translate-y-0 data-[active=true]:scale-100 data-[active=true]:opacity-100 data-[active=true]:ease-[cubic-bezier(0.23,1,0.32,1)] data-[direction=end]:bottom-4 data-[direction=end]:data-[active=false]:translate-y-full data-[direction=start]:top-4 data-[direction=start]:data-[active=false]:-translate-y-full rtl:translate-x-1/2 data-[direction=start]:[&_svg]:rotate-180";

fn message_scroller_class(class: Option<&str>) -> String {
    cn2(MESSAGE_SCROLLER_CLASS, class)
}

fn message_scroller_viewport_class(class: Option<&str>) -> String {
    cn2(MESSAGE_SCROLLER_VIEWPORT_CLASS, class)
}

fn message_scroller_content_class(class: Option<&str>) -> String {
    cn2(MESSAGE_SCROLLER_CONTENT_CLASS, class)
}

fn message_scroller_item_class(class: Option<&str>) -> String {
    cn2(MESSAGE_SCROLLER_ITEM_CLASS, class)
}

fn message_scroller_button_class(class: Option<&str>) -> String {
    cn2(MESSAGE_SCROLLER_BUTTON_CLASS, class)
}

/// Properties for [`MessageScrollerProvider`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerProviderProps {
    #[props(default, into)]
    pub auto_scroll: Option<bool>,
    #[props(default)]
    pub default_scroll_position: Option<DefaultScrollPosition>,
    #[props(default)]
    pub scroll_edge_threshold: Option<f64>,
    #[props(default)]
    pub scroll_previous_item_peek: Option<f64>,
    #[props(default)]
    pub scroll_margin: Option<f64>,
    #[props(default)]
    pub on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    pub children: Element,
}

/// Optional provider sharing a message scroller runtime across sibling controls.
#[component]
pub fn MessageScrollerProvider(props: MessageScrollerProviderProps) -> Element {
    rsx! {
        shadcn_dioxus_primitives::message_scroller::Provider {
            auto_scroll: props.auto_scroll,
            default_scroll_position: props.default_scroll_position,
            scroll_edge_threshold: props.scroll_edge_threshold,
            scroll_previous_item_peek: props.scroll_previous_item_peek,
            scroll_margin: props.scroll_margin,
            on_visibility_change: props.on_visibility_change,
            {props.children}
        }
    }
}

/// Properties for [`MessageScroller`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub auto_scroll: Option<bool>,
    #[props(default)]
    pub default_scroll_position: Option<DefaultScrollPosition>,
    #[props(default)]
    pub scroll_edge_threshold: Option<f64>,
    #[props(default)]
    pub scroll_previous_item_peek: Option<f64>,
    #[props(default)]
    pub scroll_margin: Option<f64>,
    #[props(default, into)]
    pub preserve_scroll_on_prepend: Option<bool>,
    #[props(default)]
    pub on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Root container for a conversational transcript scroller.
#[component]
pub fn MessageScroller(props: MessageScrollerProps) -> Element {
    let merged_class = message_scroller_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "message-scroller", None, false)],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::message_scroller::Root {
            id: props.id,
            class: merged_class,
            style: props.style,
            auto_scroll: props.auto_scroll,
            default_scroll_position: props.default_scroll_position,
            scroll_edge_threshold: props.scroll_edge_threshold,
            scroll_previous_item_peek: props.scroll_previous_item_peek,
            scroll_margin: props.scroll_margin,
            preserve_scroll_on_prepend: props.preserve_scroll_on_prepend,
            on_visibility_change: props.on_visibility_change,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`MessageScrollerViewport`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub preserve_scroll_on_prepend: Option<bool>,
    #[props(default)]
    pub on_scroll: Option<EventHandler<ScrollEvent>>,
    #[props(default)]
    pub on_wheel: Option<EventHandler<WheelEvent>>,
    #[props(default)]
    pub on_touch_move: Option<EventHandler<TouchEvent>>,
    #[props(default)]
    pub on_pointer_down: Option<EventHandler<PointerEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Scrollable region for [`MessageScroller`].
#[component]
pub fn MessageScrollerViewport(props: MessageScrollerViewportProps) -> Element {
    let merged_class = message_scroller_viewport_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "message-scroller-viewport",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::message_scroller::Viewport {
            id: props.id,
            class: merged_class,
            style: props.style,
            preserve_scroll_on_prepend: props.preserve_scroll_on_prepend,
            on_scroll: props.on_scroll,
            on_wheel: props.on_wheel,
            on_touch_move: props.on_touch_move,
            on_pointer_down: props.on_pointer_down,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`MessageScrollerContent`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub spacer_class_name: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Live transcript log container rendered inside [`MessageScrollerViewport`].
#[component]
pub fn MessageScrollerContent(props: MessageScrollerContentProps) -> Element {
    let merged_class = message_scroller_content_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "message-scroller-content",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::message_scroller::Content {
            id: props.id,
            class: merged_class,
            style: props.style,
            spacer_class_name: props.spacer_class_name,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`MessageScrollerItem`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub message_id: Option<String>,
    #[props(default = false)]
    pub scroll_anchor: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Individual transcript item row tracked by [`MessageScroller`].
#[component]
pub fn MessageScrollerItem(props: MessageScrollerItemProps) -> Element {
    let merged_class = message_scroller_item_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "message-scroller-item",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::message_scroller::Item {
            id: props.id,
            message_id: props.message_id,
            scroll_anchor: props.scroll_anchor,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`MessageScrollerButton`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = ButtonDirection::End)]
    pub direction: ButtonDirection,
    #[props(default = ScrollBehavior::Smooth)]
    pub behavior: ScrollBehavior,
    #[props(default = ButtonVariant::Secondary)]
    pub variant: ButtonVariant,
    #[props(default = ButtonSize::IconSm)]
    pub size: ButtonSize,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Floating jump button targeting the start or end edge of [`MessageScroller`].
#[component]
pub fn MessageScrollerButton(props: MessageScrollerButtonProps) -> Element {
    let direction = props.direction;
    let variant = props.variant;
    let size = props.size;
    let scroller_class = message_scroller_button_class(props.class.as_deref());

    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "message-scroller-button", None, false),
            Attribute::new("data-variant", variant.as_str(), None, false),
            Attribute::new("data-size", size.as_str(), None, false),
        ],
        props.attributes,
    );

    if let Some(custom_child) = props.child {
        let merged_class = button_variants(variant, size, Some(&scroller_class));
        return rsx! {
            shadcn_dioxus_primitives::message_scroller::Button {
                id: props.id,
                direction: direction,
                behavior: props.behavior,
                class: merged_class,
                style: props.style,
                on_click: props.on_click,
                child: Some(custom_child),
                attributes: attributes,
            }
        };
    }

    let sr_label = match direction {
        ButtonDirection::Start => "Scroll to start",
        ButtonDirection::End => "Scroll to end",
    };
    let button_children = props.children.unwrap_or_else(|| {
        rsx! {
            ArrowDown {}
            span {
                class: "sr-only",
                "{sr_label}"
            }
        }
    });

    let default_child = Callback::new(move |attrs: Vec<Attribute>| {
        rsx! {
            UiButton {
                variant: variant,
                size: size,
                class: scroller_class.clone(),
                attributes: attrs,
                {button_children.clone()}
            }
        }
    });

    rsx! {
        shadcn_dioxus_primitives::message_scroller::Button {
            id: props.id,
            direction: direction,
            behavior: props.behavior,
            style: props.style,
            on_click: props.on_click,
            child: Some(default_child),
            attributes: attributes,
        }
    }
}

pub use self::{
    MessageScrollerProvider as Provider,
    MessageScrollerProviderProps as ProviderProps,
    MessageScroller as Root,
    MessageScrollerProps as RootProps,
    MessageScrollerViewport as Viewport,
    MessageScrollerViewportProps as ViewportProps,
    MessageScrollerContent as Content,
    MessageScrollerContentProps as ContentProps,
    MessageScrollerItem as Item,
    MessageScrollerItemProps as ItemProps,
    MessageScrollerButton as Button,
    MessageScrollerButtonProps as ButtonProps,
    use_message_scroller as use_scroller,
    use_message_scroller_scrollable as use_scrollable,
    use_message_scroller_visibility as use_visibility,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_scroller_root_and_viewport_classes_compose() {
        let root = message_scroller_class(Some("tracking-wide"));
        let root_tokens: Vec<&str> = root.split_whitespace().collect();
        assert!(root_tokens.contains(&"relative"));
        assert!(root_tokens.contains(&"flex"));
        assert!(root_tokens.contains(&"overflow-hidden"));
        assert!(root_tokens.contains(&"tracking-wide"));

        let viewport = message_scroller_viewport_class(Some("tracking-wide"));
        let viewport_tokens: Vec<&str> = viewport.split_whitespace().collect();
        assert!(viewport_tokens.contains(&"overflow-y-auto"));
        assert!(viewport_tokens.contains(&"overscroll-contain"));
        assert!(viewport_tokens.contains(&"tracking-wide"));
    }

    #[test]
    fn message_scroller_content_item_and_button_classes_compose() {
        let content = message_scroller_content_class(Some("tracking-wide"));
        let content_tokens: Vec<&str> = content.split_whitespace().collect();
        assert!(content_tokens.contains(&"flex"));
        assert!(content_tokens.contains(&"flex-col"));
        assert!(content_tokens.contains(&"tracking-wide"));

        let item = message_scroller_item_class(Some("tracking-wide"));
        let item_tokens: Vec<&str> = item.split_whitespace().collect();
        assert!(item_tokens.contains(&"min-w-0"));
        assert!(item_tokens.contains(&"shrink-0"));
        assert!(item_tokens.contains(&"tracking-wide"));

        let button = message_scroller_button_class(Some("tracking-wide"));
        let button_tokens: Vec<&str> = button.split_whitespace().collect();
        assert!(button_tokens.contains(&"absolute"));
        assert!(button_tokens.contains(&"start-1/2"));
        assert!(button_tokens.contains(&"-translate-x-1/2"));
        assert!(button_tokens.contains(&"tracking-wide"));
    }

    #[test]
    fn message_scroller_default_scroll_position_defaults_to_none_so_provider_wins() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                MessageScrollerProvider {
                    default_scroll_position: Some(DefaultScrollPosition::Start),
                    MessageScroller {
                        MessageScrollerViewport {
                            MessageScrollerContent {
                                MessageScrollerItem { "First" }
                            }
                        }
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);
        assert!(
            !mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. }
                    if name == "data-pending-scroll"
            )),
            "omitting default_scroll_position on MessageScroller must inherit Start from Provider (no data-pending-scroll)"
        );
    }
}
