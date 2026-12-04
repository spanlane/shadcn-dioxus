use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowLeft, ArrowRight};
use shadcn_dioxus::{ButtonSize, ButtonVariant, SidebarProvider, button_variants};

use crate::components::docs_toc::DocsTableOfContents;
use crate::components::sidebar_nav::DocsSidebar;
use crate::components::site_footer::SiteFooter;
use crate::components::site_header::SiteHeader;
use crate::docs_data::TocEntry;
use crate::routes::Route;

/// Global application shell (`SiteHeader` + main routed outlet + `SiteFooter`).
#[component]
pub fn AppLayout() -> Element {
    rsx! {
        div {
            "data-slot": "layout",
            class: "group/layout relative z-10 flex min-h-svh flex-col bg-background has-data-[slot=designer]:h-svh has-data-[slot=designer]:overflow-hidden",
            SiteHeader {}
            main {
                class: "flex min-h-0 flex-1 flex-col",
                Outlet::<Route> {}
            }
            SiteFooter {}
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
        }
    }
}

/// 3-column documentation layout (`SidebarProvider` + `DocsSidebar` + routed docs outlet) nested under `AppLayout`.
#[component]
pub fn DocsLayout() -> Element {
    rsx! {
        div {
            class: "container-wrapper flex flex-1 flex-col px-2",
            SidebarProvider {
                class: "min-h-min flex-1 items-start px-0 [--top-spacing:0] lg:grid lg:grid-cols-[var(--sidebar-width)_minmax(0,1fr)] lg:[--top-spacing:calc(var(--spacing)*4)] 3xl:fixed:container 3xl:fixed:px-3",
                style: "--sidebar-width: calc(var(--spacing) * 72);",
                DocsSidebar {}
                div {
                    class: "h-full w-full",
                    Outlet::<Route> {}
                }
            }
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
        }
    }
}

/// Page wrapper pairing the bounded center documentation column with the sticky right TOC rail.
#[component]
pub fn DocPageShell(toc: Vec<TocEntry>, children: Element) -> Element {
    rsx! {
        div {
            "data-slot": "docs",
            class: "flex scroll-mt-24 items-stretch pb-8 text-[1.05rem] sm:text-[15px] xl:w-full",
            div {
                class: "flex min-w-0 flex-1 flex-col",
                div { class: "h-(--top-spacing) shrink-0" }
                div {
                    class: "mx-auto flex w-full max-w-160 min-w-0 flex-1 flex-col gap-6 px-4 py-6 text-foreground md:px-0 lg:py-8 dark:text-foreground",
                    {children}
                }
            }
            div {
                class: "sticky top-[calc(var(--header-height)+1px)] z-30 ml-auto hidden h-[90svh] w-(--sidebar-width) flex-col gap-4 overflow-hidden overscroll-none pb-8 xl:flex",
                div { class: "h-(--top-spacing) shrink-0" }
                if !toc.is_empty() {
                    div {
                        class: "scroll-fade no-scrollbar flex flex-col gap-8 overflow-y-auto px-8",
                        DocsTableOfContents { items: toc }
                    }
                }
            }
        }
    }
}

/// Compact Previous / Next navigation buttons rendered at the bottom of each documentation page.
///
/// `prev` and `next` tuples carry `(title, path)`.
#[component]
pub fn DocsPager(
    prev: Option<(&'static str, &'static str)>,
    next: Option<(&'static str, &'static str)>,
) -> Element {
    if prev.is_none() && next.is_none() {
        return rsx! {};
    }

    let prev_class = button_variants(
        ButtonVariant::Secondary,
        ButtonSize::Sm,
        Some("h-8 gap-1.5 rounded-md border-0 px-3 text-sm shadow-none has-[>svg]:px-2.5 [&_svg]:size-4"),
    );
    let next_class = button_variants(
        ButtonVariant::Secondary,
        ButtonSize::Sm,
        Some("ml-auto h-8 gap-1.5 rounded-md border-0 px-3 text-sm shadow-none has-[>svg]:px-2.5 [&_svg]:size-4"),
    );

    rsx! {
        div {
            class: "hidden h-16 w-full items-center gap-2 px-4 sm:flex sm:px-0",
            if let Some((prev_title, prev_path)) = prev {
                Link {
                    to: prev_path,
                    "data-slot": "button",
                    class: "{prev_class}",
                    ArrowLeft { class: "size-4", "aria-hidden": "true" }
                    "{prev_title}"
                }
            }
            if let Some((next_title, next_path)) = next {
                Link {
                    to: next_path,
                    "data-slot": "button",
                    class: "{next_class}",
                    "{next_title}"
                    ArrowRight { class: "size-4", "aria-hidden": "true" }
                }
            }
        }
    }
}
