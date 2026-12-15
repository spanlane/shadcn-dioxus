#![forbid(unsafe_code)]

//! Breadcrumb component family (`Breadcrumb`, `BreadcrumbList`, `BreadcrumbItem`,
//! `BreadcrumbLink`, `BreadcrumbPage`, `BreadcrumbSeparator`, `BreadcrumbEllipsis`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::icons::{ChevronRight, MoreHorizontal};
use crate::utils::cn;

/// Properties for [`Breadcrumb`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<nav>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Breadcrumb contents.
    #[props(default)]
    pub children: Element,
}

/// Displays the path to the current resource using a hierarchy of links.
#[component]
pub fn Breadcrumb(props: BreadcrumbProps) -> Element {
    let class = cn(["cn-breadcrumb", props.class.as_deref().unwrap_or("")]);

    rsx! {
        nav {
            "aria-label": "breadcrumb",
            "data-slot": "breadcrumb",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`BreadcrumbList`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbListProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<ol>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// List items and separators.
    #[props(default)]
    pub children: Element,
}

/// Ordered list container for breadcrumb items.
#[component]
pub fn BreadcrumbList(props: BreadcrumbListProps) -> Element {
    let class = cn([
        "cn-breadcrumb-list flex flex-wrap items-center wrap-break-word",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        ol {
            "data-slot": "breadcrumb-list",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`BreadcrumbItem`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbItemProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<li>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item contents.
    #[props(default)]
    pub children: Element,
}

/// Individual breadcrumb list item.
#[component]
pub fn BreadcrumbItem(props: BreadcrumbItemProps) -> Element {
    let class = cn([
        "cn-breadcrumb-item inline-flex items-center",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        li {
            "data-slot": "breadcrumb-item",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`BreadcrumbLink`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbLinkProps {
    /// Optional `href` forwarded onto the anchor element (or polymorphic child).
    #[props(default, into)]
    pub href: Option<String>,
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<a>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Link label contents.
    #[props(default)]
    pub children: Element,
}

/// Navigable link inside a [`BreadcrumbItem`].
#[component]
pub fn BreadcrumbLink(props: BreadcrumbLinkProps) -> Element {
    let merged_class = cn(["cn-breadcrumb-link", props.class.as_deref().unwrap_or("")]);

    let mut base = vec![
        Attribute::new("data-slot", "breadcrumb-link", None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    if let Some(href) = props.href {
        base.push(Attribute::new("href", href, None, false));
    }

    let merged = merge_props(base, props.attributes);
    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        a {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`BreadcrumbPage`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbPageProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Current page label.
    #[props(default)]
    pub children: Element,
}

/// Non-interactive label representing the current page in a [`Breadcrumb`].
#[component]
pub fn BreadcrumbPage(props: BreadcrumbPageProps) -> Element {
    let class = cn(["cn-breadcrumb-page", props.class.as_deref().unwrap_or("")]);

    rsx! {
        span {
            "data-slot": "breadcrumb-page",
            role: "link",
            "aria-disabled": "true",
            "aria-current": "page",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`BreadcrumbSeparator`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbSeparatorProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<li>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom separator content; defaults to [`ChevronRight`] with `"cn-rtl-flip"`.
    #[props(default)]
    pub children: Option<Element>,
}

/// Visual separator between breadcrumb items.
#[component]
pub fn BreadcrumbSeparator(props: BreadcrumbSeparatorProps) -> Element {
    let class = cn([
        "cn-breadcrumb-separator",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        li {
            "data-slot": "breadcrumb-separator",
            role: "presentation",
            "aria-hidden": "true",
            class: "{class}",
            ..props.attributes,
            if let Some(children) = props.children {
                {children}
            } else {
                ChevronRight { class: "cn-rtl-flip" }
            }
        }
    }
}

/// Properties for [`BreadcrumbEllipsis`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbEllipsisProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Collapsed ellipsis indicator for truncated breadcrumb trails.
#[component]
pub fn BreadcrumbEllipsis(props: BreadcrumbEllipsisProps) -> Element {
    let class = cn([
        "cn-breadcrumb-ellipsis flex items-center justify-center",
        props.class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        span {
            "data-slot": "breadcrumb-ellipsis",
            role: "presentation",
            "aria-hidden": "true",
            class: "{class}",
            ..props.attributes,
            MoreHorizontal {}
            span { class: "sr-only", "More" }
        }
    }
}

pub use self::{
    Breadcrumb as Root,
    BreadcrumbProps as RootProps,
    BreadcrumbList as List,
    BreadcrumbListProps as ListProps,
    BreadcrumbItem as Item,
    BreadcrumbItemProps as ItemProps,
    BreadcrumbLink as Link,
    BreadcrumbLinkProps as LinkProps,
    BreadcrumbPage as Page,
    BreadcrumbPageProps as PageProps,
    BreadcrumbSeparator as Separator,
    BreadcrumbSeparatorProps as SeparatorProps,
    BreadcrumbEllipsis as Ellipsis,
    BreadcrumbEllipsisProps as EllipsisProps,
};
