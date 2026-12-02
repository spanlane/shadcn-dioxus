use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight};
use monoxus::foundation::shared::Orientation;
use monoxus::scroll_area::{
    ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaType, ScrollAreaViewport,
};
use monoxus::separator::{SeparatorOrientation, SeparatorRoot};

use crate::components::sidebar_nav::SidebarNav;
use crate::components::site_header::SiteHeader;
use crate::docs_data::{TocEntry, prev_next_for_path};
use crate::routes::Route;

/// Full-width site shell layout (`SiteHeader` + full-width routed page outlet) for galleries.
#[component]
pub fn SiteShellLayout() -> Element {
    rsx! {
        div {
            class: "flex min-h-screen flex-col bg-background text-foreground",
            SiteHeader {}
            main {
                class: "mx-auto w-full max-w-[1440px] flex-1 px-4 py-8 sm:px-6 lg:px-8",
                Outlet::<Route> {}
            }
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
        }
    }
}

/// Outer 3-column documentation layout (`SiteHeader` + `SidebarNav` + routed page outlet).
#[component]
pub fn DocsLayout() -> Element {
    rsx! {
        div {
            class: "min-h-screen bg-background text-foreground",
            SiteHeader {}
            div {
                class: "mx-auto flex w-full max-w-[1440px] px-4 sm:px-6 lg:px-8",
                SidebarNav {}
                main {
                    class: "min-w-0 flex-1 py-8 lg:pl-8",
                    Outlet::<Route> {}
                }
                // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
                {()}
            }
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
        }
    }
}

/// Page wrapper pairing main documentation content + bottom pager with the sticky right TOC.
#[component]
pub fn DocPageShell(toc: Vec<TocEntry>, current_path: String, children: Element) -> Element {
    rsx! {
        div {
            class: "grid grid-cols-1 gap-10 xl:grid-cols-[minmax(0,1fr)_220px]",
            article {
                class: "min-w-0 max-w-[780px]",
                {children}
                DocsPager { current_path }
            }
            aside {
                aria_label: "On this page",
                class: "hidden xl:block",
                if !toc.is_empty() {
                    ScrollAreaRoot {
                        r#type: ScrollAreaType::Hover,
                        class: "sticky top-[103px] max-h-[calc(100vh-120px)] w-full overflow-hidden",
                        ScrollAreaViewport {
                            class: "max-h-[calc(100vh-120px)] w-full overscroll-contain px-1 pr-3 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring",
                            h4 {
                                class: "mb-3 text-xs font-semibold tracking-wider text-foreground uppercase",
                                "On this page"
                            }
                            ul {
                                class: "space-y-1.5 border-l border-border text-[13px]",
                                for item in toc.iter() {
                                    {
                                        let pad = if item.level >= 3 { "pl-6" } else { "pl-3.5" };
                                        let href = format!("#{}", item.id);
                                        rsx! {
                                            li {
                                                key: "{item.id}",
                                                a {
                                                    href: "{href}",
                                                    class: "block rounded-sm py-0.5 text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring {pad}",
                                                    "{item.text}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        ScrollAreaScrollbar {
                            orientation: Orientation::Vertical,
                            class: "flex w-2 touch-none select-none p-0.5 opacity-0 transition-opacity duration-150 data-[state=visible]:opacity-100",
                            ScrollAreaThumb {
                                class: "relative flex-1 rounded-full bg-border hover:bg-muted-foreground/60",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Previous / Next navigation cards rendered at the bottom of each documentation page.
#[component]
pub fn DocsPager(current_path: String) -> Element {
    let (prev, next) = prev_next_for_path(&current_path);
    if prev.is_none() && next.is_none() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "mt-14 space-y-6",
            SeparatorRoot {
                orientation: SeparatorOrientation::Horizontal,
                decorative: true,
                class: "h-px w-full bg-border",
            }
            div {
                class: "grid grid-cols-1 gap-4 sm:grid-cols-2",
                if let Some(prev_item) = prev {
                    Link {
                        to: prev_item.path,
                        class: "group flex items-center gap-3 rounded-lg border border-border bg-card p-4 transition-colors hover:bg-accent/50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        ChevronLeft {
                            class: "h-4 w-4 shrink-0 text-muted-foreground transition-transform group-hover:-translate-x-0.5 group-hover:text-foreground",
                            "aria-hidden": "true",
                        }
                        div {
                            class: "min-w-0",
                            div { class: "text-xs text-muted-foreground", "Previous" }
                            div { class: "truncate text-sm font-medium text-foreground", "{prev_item.title}" }
                        }
                    }
                } else {
                    div {}
                }
                if let Some(next_item) = next {
                    Link {
                        to: next_item.path,
                        class: "group flex items-center justify-end gap-3 rounded-lg border border-border bg-card p-4 text-right transition-colors hover:bg-accent/50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        div {
                            class: "min-w-0",
                            div { class: "text-xs text-muted-foreground", "Next" }
                            div { class: "truncate text-sm font-medium text-foreground", "{next_item.title}" }
                        }
                        ChevronRight {
                            class: "h-4 w-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 group-hover:text-foreground",
                            "aria-hidden": "true",
                        }
                    }
                }
            }
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
        }
    }
}
