//! Carousel components composed atop `monoxus::carousel`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::shared::Direction as MonoxusDirection;

use crate::icons::{ChevronLeft, ChevronRight};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};

pub use monoxus::carousel::{
    CarouselAlign, CarouselApi, CarouselOptions, CarouselOrientation, use_carousel,
};

const CAROUSEL_ROOT_CLASS: &str = "relative";
const CAROUSEL_VIEWPORT_CLASS: &str = "overflow-hidden";
const CAROUSEL_PREVIOUS_CLASS: &str = "cn-carousel-previous absolute touch-manipulation";
const CAROUSEL_NEXT_CLASS: &str = "cn-carousel-next absolute touch-manipulation";

fn carousel_content_class(orientation: CarouselOrientation, class: Option<&str>) -> String {
    let axis = match orientation {
        CarouselOrientation::Horizontal => "-ms-4",
        CarouselOrientation::Vertical => "-mt-4 flex-col",
    };
    crate::utils::cn(["flex", axis, class.unwrap_or_default()])
}

fn carousel_item_class(orientation: CarouselOrientation, class: Option<&str>) -> String {
    let padding = match orientation {
        CarouselOrientation::Horizontal => "ps-4",
        CarouselOrientation::Vertical => "pt-4",
    };
    crate::utils::cn([
        "min-w-0 shrink-0 grow-0 basis-full",
        padding,
        class.unwrap_or_default(),
    ])
}

fn carousel_previous_class(orientation: CarouselOrientation, class: Option<&str>) -> String {
    let pos = match orientation {
        CarouselOrientation::Horizontal => "top-1/2 -start-12 -translate-y-1/2",
        CarouselOrientation::Vertical => "-top-12 left-1/2 -translate-x-1/2 rotate-90",
    };
    crate::utils::cn([CAROUSEL_PREVIOUS_CLASS, pos, class.unwrap_or_default()])
}

fn carousel_next_class(orientation: CarouselOrientation, class: Option<&str>) -> String {
    let pos = match orientation {
        CarouselOrientation::Horizontal => "top-1/2 -end-12 -translate-y-1/2",
        CarouselOrientation::Vertical => "-bottom-12 left-1/2 -translate-x-1/2 rotate-90",
    };
    crate::utils::cn([CAROUSEL_NEXT_CLASS, pos, class.unwrap_or_default()])
}

/// Properties for [`Carousel`].
#[derive(Clone, PartialEq, Props)]
pub struct CarouselProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub opts: Option<CarouselOptions>,
    #[props(default)]
    pub orientation: Option<CarouselOrientation>,
    #[props(default)]
    pub dir: Option<MonoxusDirection>,
    #[props(default)]
    pub loop_slides: Option<bool>,
    #[props(default)]
    pub disabled: Option<bool>,
    #[props(default)]
    pub slide_count: Option<usize>,
    #[props(default)]
    pub set_api: Option<EventHandler<CarouselApi>>,
    #[props(default)]
    pub on_select: Option<EventHandler<usize>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Root carousel region with keyboard navigation and reactive [`CarouselApi`] context.
#[component]
pub fn Carousel(props: CarouselProps) -> Element {
    let merged_class = crate::utils::cn2(CAROUSEL_ROOT_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "carousel", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::carousel::CarouselRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            opts: props.opts,
            orientation: props.orientation,
            dir: props.dir,
            loop_slides: props.loop_slides,
            disabled: props.disabled,
            slide_count: props.slide_count,
            set_api: props.set_api,
            on_select: props.on_select,
            on_key_down: props.on_key_down,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CarouselContent`].
#[derive(Clone, PartialEq, Props)]
pub struct CarouselContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub viewport_class: Option<String>,
    #[props(default, into)]
    pub viewport_style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Overflow-hidden viewport and flex slide track for [`CarouselItem`]s.
#[component]
pub fn CarouselContent(props: CarouselContentProps) -> Element {
    let orientation = use_carousel().orientation();
    let merged_class = carousel_content_class(orientation, props.class.as_deref());
    let merged_viewport_class =
        crate::utils::cn2(CAROUSEL_VIEWPORT_CLASS, props.viewport_class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "carousel-content", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::carousel::CarouselContent {
            id: props.id,
            class: merged_class,
            style: props.style,
            viewport_class: merged_viewport_class,
            viewport_style: props.viewport_style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CarouselItem`].
#[derive(Clone, PartialEq, Props)]
pub struct CarouselItemProps {
    #[props(default)]
    pub index: Option<usize>,
    #[props(default)]
    pub in_view: Option<bool>,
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

/// Individual slide inside [`CarouselContent`].
#[component]
pub fn CarouselItem(props: CarouselItemProps) -> Element {
    let orientation = use_carousel().orientation();
    let merged_class = carousel_item_class(orientation, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "carousel-item", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::carousel::CarouselItem {
            index: props.index,
            in_view: props.in_view,
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CarouselPrevious`].
#[derive(Clone, PartialEq, Props)]
pub struct CarouselPreviousProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ButtonVariant::Outline)]
    pub variant: ButtonVariant,
    #[props(default = ButtonSize::IconSm)]
    pub size: ButtonSize,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Styled previous-slide button wired to `monoxus::carousel::CarouselPrevious`.
#[component]
pub fn CarouselPrevious(props: CarouselPreviousProps) -> Element {
    let api = use_carousel();
    let orientation = api.orientation();
    let effective_disabled = props.disabled || !api.can_scroll_prev();
    let merged_class = carousel_previous_class(orientation, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "carousel-previous",
            None,
            false,
        )],
        props.attributes,
    );
    let variant = props.variant;
    let size = props.size;
    let style = props.style;
    let custom_children = props.children;

    rsx! {
        monoxus::carousel::CarouselPrevious {
            id: props.id,
            disabled: props.disabled,
            on_click: props.on_click,
            attributes: attributes,
            child: Callback::new(move |attrs: Vec<Attribute>| {
                rsx! {
                    Button {
                        variant: variant,
                        size: size,
                        class: merged_class.clone(),
                        style: style.clone(),
                        disabled: effective_disabled,
                        attributes: attrs,
                        if let Some(children) = custom_children.clone() {
                            {children}
                        } else {
                            ChevronLeft { class: "cn-rtl-flip" }
                            span { class: "sr-only", "Previous slide" }
                        }
                    }
                }
            }),
        }
    }
}

/// Properties for [`CarouselNext`].
#[derive(Clone, PartialEq, Props)]
pub struct CarouselNextProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ButtonVariant::Outline)]
    pub variant: ButtonVariant,
    #[props(default = ButtonSize::IconSm)]
    pub size: ButtonSize,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Styled next-slide button wired to `monoxus::carousel::CarouselNext`.
#[component]
pub fn CarouselNext(props: CarouselNextProps) -> Element {
    let api = use_carousel();
    let orientation = api.orientation();
    let effective_disabled = props.disabled || !api.can_scroll_next();
    let merged_class = carousel_next_class(orientation, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "carousel-next", None, false)],
        props.attributes,
    );
    let variant = props.variant;
    let size = props.size;
    let style = props.style;
    let custom_children = props.children;

    rsx! {
        monoxus::carousel::CarouselNext {
            id: props.id,
            disabled: props.disabled,
            on_click: props.on_click,
            attributes: attributes,
            child: Callback::new(move |attrs: Vec<Attribute>| {
                rsx! {
                    Button {
                        variant: variant,
                        size: size,
                        class: merged_class.clone(),
                        style: style.clone(),
                        disabled: effective_disabled,
                        attributes: attrs,
                        if let Some(children) = custom_children.clone() {
                            {children}
                        } else {
                            ChevronRight { class: "cn-rtl-flip" }
                            span { class: "sr-only", "Next slide" }
                        }
                    }
                }
            }),
        }
    }
}

pub use self::{
    Carousel as Root,
    CarouselProps as RootProps,
    CarouselContent as Content,
    CarouselContentProps as ContentProps,
    CarouselItem as Item,
    CarouselItemProps as ItemProps,
    CarouselPrevious as Previous,
    CarouselPreviousProps as PreviousProps,
    CarouselNext as Next,
    CarouselNextProps as NextProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carousel_class_helpers_apply_blitz_safe_positioning() {
        let h_content =
            carousel_content_class(CarouselOrientation::Horizontal, Some("tracking-wide"));
        let h_content_tokens: Vec<&str> = h_content.split_whitespace().collect();
        assert!(h_content_tokens.contains(&"flex"));
        assert!(h_content_tokens.contains(&"-ms-4"));
        assert!(h_content_tokens.contains(&"tracking-wide"));

        let v_content = carousel_content_class(CarouselOrientation::Vertical, None);
        let v_content_tokens: Vec<&str> = v_content.split_whitespace().collect();
        assert!(v_content_tokens.contains(&"-mt-4"));
        assert!(v_content_tokens.contains(&"flex-col"));

        let h_item = carousel_item_class(CarouselOrientation::Horizontal, Some("tracking-wide"));
        let h_item_tokens: Vec<&str> = h_item.split_whitespace().collect();
        assert!(h_item_tokens.contains(&"basis-full"));
        assert!(h_item_tokens.contains(&"ps-4"));
        assert!(h_item_tokens.contains(&"tracking-wide"));

        let v_item = carousel_item_class(CarouselOrientation::Vertical, None);
        let v_item_tokens: Vec<&str> = v_item.split_whitespace().collect();
        assert!(v_item_tokens.contains(&"pt-4"));

        let h_prev =
            carousel_previous_class(CarouselOrientation::Horizontal, Some("tracking-wide"));
        let h_prev_tokens: Vec<&str> = h_prev.split_whitespace().collect();
        assert!(h_prev_tokens.contains(&"absolute"));
        assert!(h_prev_tokens.contains(&"top-1/2"));
        assert!(h_prev_tokens.contains(&"-start-12"));
        assert!(h_prev_tokens.contains(&"-translate-y-1/2"));
        assert!(h_prev_tokens.contains(&"tracking-wide"));

        let h_next = carousel_next_class(CarouselOrientation::Horizontal, None);
        let h_next_tokens: Vec<&str> = h_next.split_whitespace().collect();
        assert!(h_next_tokens.contains(&"top-1/2"));
        assert!(h_next_tokens.contains(&"-end-12"));
        assert!(h_next_tokens.contains(&"-translate-y-1/2"));

        let v_prev = carousel_previous_class(CarouselOrientation::Vertical, None);
        let v_prev_tokens: Vec<&str> = v_prev.split_whitespace().collect();
        assert!(v_prev_tokens.contains(&"-top-12"));
        assert!(v_prev_tokens.contains(&"rotate-90"));

        let v_next = carousel_next_class(CarouselOrientation::Vertical, None);
        let v_next_tokens: Vec<&str> = v_next.split_whitespace().collect();
        assert!(v_next_tokens.contains(&"-bottom-12"));
        assert!(v_next_tokens.contains(&"rotate-90"));
    }

    #[test]
    fn carousel_mounts_with_items_and_controls_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Carousel {
                    CarouselContent {
                        CarouselItem { "Slide 1" }
                        CarouselItem { "Slide 2" }
                        CarouselItem { "Slide 3" }
                    }
                    CarouselPrevious {}
                    CarouselNext {}
                }
            }
        });
        dom.rebuild_in_place();
    }
}
