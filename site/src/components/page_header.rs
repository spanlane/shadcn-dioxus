use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowRight;
use shadcn_dioxus::{BadgeVariant, badge_variants, cn};

use crate::docs_data::SHADCN_DIOXUS_VERSION;
use crate::routes::Route;

/// Centered hero header section mirroring shadcn/ui v4 `PageHeader`.
#[component]
pub fn PageHeader(
    #[props(default, into)] class: Option<String>,
    children: Element,
) -> Element {
    let section_class = cn(["border-grid", class.as_deref().unwrap_or("")]);

    rsx! {
        section {
            class: "{section_class}",
            div {
                class: "container-wrapper",
                div {
                    class: "container flex flex-col items-center gap-2 px-6 py-8 text-center md:py-16 lg:py-20 xl:gap-4",
                    {children}
                }
            }
        }
    }
}

/// Primary hero heading inside [`PageHeader`].
#[component]
pub fn PageHeaderHeading(
    #[props(default, into)] class: Option<String>,
    children: Element,
) -> Element {
    let heading_class = cn([
        "leading-tighter max-w-3xl text-3xl font-semibold tracking-tight text-balance text-primary lg:leading-[1.1] lg:font-semibold xl:text-5xl xl:tracking-tighter",
        class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        h1 {
            class: "{heading_class}",
            {children}
        }
    }
}

/// Supporting lead copy inside [`PageHeader`].
#[component]
pub fn PageHeaderDescription(
    #[props(default, into)] class: Option<String>,
    children: Element,
) -> Element {
    let description_class = cn([
        "max-w-4xl text-base text-balance text-foreground sm:text-lg",
        class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        p {
            class: "{description_class}",
            {children}
        }
    }
}

/// Action button row inside [`PageHeader`].
#[component]
pub fn PageActions(
    #[props(default, into)] class: Option<String>,
    children: Element,
) -> Element {
    let actions_class = cn([
        "flex w-full items-center justify-center gap-2 pt-2 **:data-[slot=button]:shadow-none",
        class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            class: "{actions_class}",
            {children}
        }
    }
}

/// Release announcement badge linking to the changelog page.
#[component]
pub fn Announcement(
    #[props(default, into)] label: Option<String>,
    #[props(default, into)] class: Option<String>,
) -> Element {
    let text = label.unwrap_or_else(|| {
        format!("v{SHADCN_DIOXUS_VERSION} · Monoxus & Tailwind v4")
    });
    let extra_class = cn(["bg-muted", class.as_deref().unwrap_or("")]);
    let badge_class = badge_variants(BadgeVariant::Secondary, Some(extra_class.as_str()));

    rsx! {
        span {
            class: "style-nova inline-flex",
            Link {
                to: Route::DocPageView {
                    slug: vec!["changelog".to_string()],
                },
                class: "{badge_class}",
                "data-slot": "badge",
                "data-variant": "secondary",
                "{text}"
                ArrowRight { class: "size-3", "aria-hidden": "true" }
            }
        }
    }
}

/// Horizontal sub-navigation bar wrapper mirroring shadcn/ui v4 `PageNav`.
#[component]
pub fn PageNav(
    #[props(default, into)] id: Option<String>,
    #[props(default, into)] class: Option<String>,
    children: Element,
) -> Element {
    let nav_class = cn([
        "container-wrapper scroll-mt-24",
        class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        div {
            id: id,
            class: "{nav_class}",
            div {
                class: "container flex items-center justify-between gap-4 py-4",
                {children}
            }
        }
    }
}
