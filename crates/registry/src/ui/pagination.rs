//! Pagination navigation components — both static `shadcn-ui` compound links
//! and stateful `monoxus::pagination` wrappers.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::shared::{Direction, Orientation};

pub use monoxus::pagination::{PageData, PageItem, PageRange, PaginationSnapshot};

use crate::icons::{ChevronLeft, ChevronRight, MoreHorizontal};
use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};

const PAGINATION_CLASS: &str = "mx-auto flex w-full justify-center";
const PAGINATION_CONTENT_CLASS: &str = "cn-pagination-content flex items-center";
const PAGINATION_ELLIPSIS_CLASS: &str = "cn-pagination-ellipsis flex items-center justify-center";
const PAGINATION_PREVIOUS_CLASS: &str = "cn-pagination-previous";
const PAGINATION_NEXT_CLASS: &str = "cn-pagination-next";
const PAGINATION_STATEFUL_PAGE_SELECTED_CLASS: &str =
    "data-selected:border data-selected:border-input data-selected:bg-background data-selected:shadow-xs dark:data-selected:bg-input/30 dark:data-selected:border-input";

fn pagination_link_class(is_active: bool, size: ButtonSize, class: Option<&str>) -> String {
    let variant = if is_active {
        ButtonVariant::Outline
    } else {
        ButtonVariant::Ghost
    };
    button_variants(variant, size, class)
}

fn pagination_stateful_page_class(size: ButtonSize, class: Option<&str>) -> String {
    let base = button_variants(
        ButtonVariant::Ghost,
        size,
        Some(PAGINATION_STATEFUL_PAGE_SELECTED_CLASS),
    );
    crate::utils::cn2(&base, class)
}

fn render_default_pagination_body(snapshot: PaginationSnapshot) -> Element {
    rsx! {
        PaginationContent {
            PaginationItem {
                PaginationPrevButton {}
            }
            for item in snapshot.pages {
                match item {
                    PageItem::Page { value, key } => rsx! {
                        PaginationItem {
                            key: "{key}",
                            PaginationPage {
                                page: PageData::new(value),
                            }
                        }
                    },
                    PageItem::Ellipsis { key } => rsx! {
                        PaginationItem {
                            key: "{key}",
                            PaginationEllipsis {}
                        }
                    },
                }
            }
            PaginationItem {
                PaginationNextButton {}
            }
        }
    }
}

/// Properties for [`Pagination`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Top-level navigation landmark (`<nav>`) for pagination controls.
#[component]
pub fn Pagination(props: PaginationProps) -> Element {
    let merged_class = crate::utils::cn2(PAGINATION_CLASS, props.class.as_deref());

    rsx! {
        nav {
            role: "navigation",
            "aria-label": "pagination",
            "data-slot": "pagination",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`PaginationContent`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationContentProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Unordered list container (`<ul>`) for pagination items.
#[component]
pub fn PaginationContent(props: PaginationContentProps) -> Element {
    let merged_class = crate::utils::cn2(PAGINATION_CONTENT_CLASS, props.class.as_deref());

    rsx! {
        ul {
            "data-slot": "pagination-content",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`PaginationItem`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationItemProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// List item container (`<li>`) for an individual pagination control.
#[component]
pub fn PaginationItem(props: PaginationItemProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));

    rsx! {
        li {
            "data-slot": "pagination-item",
            class: merged_class,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`PaginationLink`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationLinkProps {
    #[props(default = false)]
    pub is_active: bool,
    #[props(default = ButtonSize::Icon)]
    pub size: ButtonSize,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Anchor-styled pagination link using [`button_variants`].
#[component]
pub fn PaginationLink(props: PaginationLinkProps) -> Element {
    let merged_class = pagination_link_class(props.is_active, props.size, props.class.as_deref());
    let aria_current = props.is_active.then_some("page");
    let data_active = if props.is_active { "true" } else { "false" };
    let on_click = props.on_click;

    rsx! {
        a {
            href: props.href,
            "aria-current": aria_current,
            "data-slot": "pagination-link",
            "data-active": data_active,
            class: "{merged_class}",
            onclick: move |evt| {
                if let Some(handler) = on_click {
                    handler.call(evt);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`PaginationPrevious`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationPreviousProps {
    #[props(default = String::from("Previous"), into)]
    pub text: String,
    #[props(default = false)]
    pub is_active: bool,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Previous-page link with leading [`ChevronLeft`] icon.
#[component]
pub fn PaginationPrevious(props: PaginationPreviousProps) -> Element {
    let merged_class = crate::utils::cn2(PAGINATION_PREVIOUS_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "aria-label",
            "Go to previous page",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        PaginationLink {
            is_active: props.is_active,
            size: ButtonSize::Default,
            href: props.href,
            class: merged_class,
            on_click: props.on_click,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            } else {
                ChevronLeft {
                    class: "cn-rtl-flip",
                    "data-icon": "inline-start",
                }
                span {
                    class: "hidden sm:block",
                    "{props.text}"
                }
            }
        }
    }
}

/// Properties for [`PaginationNext`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationNextProps {
    #[props(default = String::from("Next"), into)]
    pub text: String,
    #[props(default = false)]
    pub is_active: bool,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Next-page link with trailing [`ChevronRight`] icon.
#[component]
pub fn PaginationNext(props: PaginationNextProps) -> Element {
    let merged_class = crate::utils::cn2(PAGINATION_NEXT_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("aria-label", "Go to next page", None, false)],
        props.attributes,
    );

    rsx! {
        PaginationLink {
            is_active: props.is_active,
            size: ButtonSize::Default,
            href: props.href,
            class: merged_class,
            on_click: props.on_click,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            } else {
                span {
                    class: "hidden sm:block",
                    "{props.text}"
                }
                ChevronRight {
                    class: "cn-rtl-flip",
                    "data-icon": "inline-end",
                }
            }
        }
    }
}

/// Properties for [`PaginationEllipsis`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationEllipsisProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Non-interactive ellipsis indicator for collapsed page ranges.
#[component]
pub fn PaginationEllipsis(props: PaginationEllipsisProps) -> Element {
    let merged_class = crate::utils::cn2(PAGINATION_ELLIPSIS_CLASS, props.class.as_deref());

    rsx! {
        span {
            "aria-hidden": "true",
            "data-slot": "pagination-ellipsis",
            class: "{merged_class}",
            ..props.attributes,
            MoreHorizontal {}
            span {
                class: "sr-only",
                "More pages"
            }
        }
    }
}

/// Properties for stateful [`PaginationRoot`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    pub count: usize,
    #[props(default = 1)]
    pub per_page: usize,
    #[props(default = 1)]
    pub sibling_count: usize,
    #[props(default)]
    pub page: Option<usize>,
    #[props(default = 1)]
    pub default_page: usize,
    #[props(default)]
    pub on_page_change: Option<EventHandler<usize>>,
    #[props(default = false)]
    pub loop_focus: bool,
    #[props(default)]
    pub orientation: Orientation,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default, into)]
    pub aria_label: Option<String>,
    #[props(default, into)]
    pub role: Option<String>,
    #[props(default)]
    pub render_children: Option<Callback<PaginationSnapshot, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Stateful pagination root wrapping `monoxus::pagination::PaginationRoot`.
///
/// Renders a complete styled pagination bar automatically when neither
/// `children` nor `render_children` is provided.
#[component]
pub fn PaginationRoot(props: PaginationRootProps) -> Element {
    let merged_class = crate::utils::cn2(PAGINATION_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "pagination", None, false)],
        props.attributes,
    );

    let has_custom_children = props.children.is_some();
    let effective_render_children = match (props.render_children, has_custom_children) {
        (Some(cb), _) => Some(cb),
        (None, true) => None,
        (None, false) => Some(Callback::new(render_default_pagination_body)),
    };

    rsx! {
        monoxus::pagination::PaginationRoot {
            id: props.id,
            count: props.count,
            per_page: props.per_page,
            sibling_count: props.sibling_count,
            page: props.page,
            default_page: props.default_page,
            on_page_change: props.on_page_change,
            loop_focus: props.loop_focus,
            orientation: props.orientation,
            dir: props.dir,
            aria_label: props.aria_label,
            role: props.role,
            render_children: effective_render_children,
            on_mounted: props.on_mounted,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            }
        }
    }
}

/// Properties for stateful [`PaginationPage`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationPageProps {
    #[props(default, into)]
    pub id: Option<String>,
    pub page: PageData,
    #[props(default = ButtonSize::Icon)]
    pub size: ButtonSize,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub aria_label: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Stateful page button wrapping `monoxus::pagination::PaginationPage`.
#[component]
pub fn PaginationPage(props: PaginationPageProps) -> Element {
    let merged_class = pagination_stateful_page_class(props.size, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "pagination-link", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::pagination::PaginationPage {
            id: props.id,
            page: props.page,
            disabled: props.disabled,
            aria_label: props.aria_label,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for stateful [`PaginationPrevButton`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationPrevButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = String::from("Previous"), into)]
    pub text: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Stateful previous-page button wrapping `monoxus::pagination::PaginationPrevButton`.
#[component]
pub fn PaginationPrevButton(props: PaginationPrevButtonProps) -> Element {
    let base = button_variants(
        ButtonVariant::Ghost,
        ButtonSize::Default,
        Some(PAGINATION_PREVIOUS_CLASS),
    );
    let merged_class = crate::utils::cn2(&base, props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "pagination-previous", None, false),
            Attribute::new("aria-label", "Go to previous page", None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::pagination::PaginationPrevButton {
            id: props.id,
            disabled: props.disabled,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            } else {
                ChevronLeft {
                    class: "cn-rtl-flip",
                    "data-icon": "inline-start",
                }
                span {
                    class: "hidden sm:block",
                    "{props.text}"
                }
            }
        }
    }
}

/// Properties for stateful [`PaginationNextButton`].
#[derive(Clone, PartialEq, Props)]
pub struct PaginationNextButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = String::from("Next"), into)]
    pub text: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Stateful next-page button wrapping `monoxus::pagination::PaginationNextButton`.
#[component]
pub fn PaginationNextButton(props: PaginationNextButtonProps) -> Element {
    let base = button_variants(
        ButtonVariant::Ghost,
        ButtonSize::Default,
        Some(PAGINATION_NEXT_CLASS),
    );
    let merged_class = crate::utils::cn2(&base, props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "pagination-next", None, false),
            Attribute::new("aria-label", "Go to next page", None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::pagination::PaginationNextButton {
            id: props.id,
            disabled: props.disabled,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            } else {
                span {
                    class: "hidden sm:block",
                    "{props.text}"
                }
                ChevronRight {
                    class: "cn-rtl-flip",
                    "data-icon": "inline-end",
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_link_switches_between_outline_and_ghost() {
        let active = pagination_link_class(true, ButtonSize::Icon, Some("tracking-wide"));
        let active_tokens: Vec<&str> = active.split_whitespace().collect();
        for token in ButtonVariant::Outline
            .cn_class()
            .split_whitespace()
            .chain(ButtonSize::Icon.cn_class().split_whitespace())
        {
            assert!(
                active_tokens.contains(&token),
                "missing active token `{token}` in: {active}"
            );
        }
        assert!(active_tokens.contains(&"tracking-wide"));

        let inactive = pagination_link_class(false, ButtonSize::Icon, None);
        let inactive_tokens: Vec<&str> = inactive.split_whitespace().collect();
        for token in ButtonVariant::Ghost.cn_class().split_whitespace() {
            assert!(
                inactive_tokens.contains(&token),
                "missing inactive token `{token}` in: {inactive}"
            );
        }
    }

    #[test]
    fn pagination_static_and_stateful_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                div {
                    Pagination {
                        PaginationContent {
                            PaginationItem { PaginationPrevious { href: "#prev" } }
                            PaginationItem { PaginationLink { href: "#1", is_active: true, "1" } }
                            PaginationItem { PaginationLink { href: "#2", "2" } }
                            PaginationItem { PaginationEllipsis {} }
                            PaginationItem { PaginationNext { href: "#next" } }
                        }
                    }
                    PaginationRoot {
                        count: 100,
                        per_page: 10,
                        default_page: 2,
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
