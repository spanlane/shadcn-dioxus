use dioxus::prelude::*;
use monoxus::foundation::shared::Orientation;
use monoxus::scroll_area::{
    ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaType, ScrollAreaViewport,
};

use crate::docs_data::nav_sections;
use crate::routes::Route;

/// Sticky left documentation sidebar (`240px`) on desktop viewports.
#[component]
pub fn SidebarNav() -> Element {
    rsx! {
        aside {
            aria_label: "Documentation navigation",
            class: "sticky top-(--header-height) hidden h-[calc(100svh-var(--header-height))] w-[240px] shrink-0 self-start lg:block",
            ScrollAreaRoot {
                r#type: ScrollAreaType::Hover,
                class: "h-full w-full overflow-hidden border-r border-border pr-3",
                ScrollAreaViewport {
                    class: "h-full w-full overscroll-contain px-1 py-6 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring",
                    SidebarNavList {}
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

/// Shared grouped sidebar navigation list used by both desktop sidebar and mobile drawer.
#[component]
pub fn SidebarNavList(#[props(default)] on_navigate: Option<EventHandler<()>>) -> Element {
    let current_route = use_route::<Route>().to_string();
    let current_path = current_route
        .split(['?', '#'])
        .next()
        .unwrap_or(&current_route)
        .trim_end_matches('/');
    let sections = nav_sections();

    rsx! {
        nav {
            class: "space-y-6",
            for section in sections.iter() {
                div {
                    key: "{section.title}",
                    class: "space-y-1.5",
                    h4 {
                        class: "px-2.5 text-xs font-semibold tracking-wider text-muted-foreground uppercase",
                        "{section.title}"
                    }
                    ul {
                        class: "space-y-0.5",
                        for item in section.items.iter() {
                            {
                                let is_active = current_path == item.path.trim_end_matches('/');
                                let link_cls = if is_active {
                                    "flex items-center justify-between rounded-md bg-accent px-2.5 py-1.5 text-sm font-medium text-accent-foreground transition-colors focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                                } else {
                                    "flex items-center justify-between rounded-md px-2.5 py-1.5 text-sm text-muted-foreground transition-colors hover:bg-accent/60 hover:text-foreground aria-[current=page]:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                                };
                                let path = item.path;
                                rsx! {
                                    li {
                                        key: "{item.path}",
                                        Link {
                                            to: path,
                                            class: "{link_cls}",
                                            "aria-current": is_active.then_some("page"),
                                            "data-active": is_active.then_some(""),
                                            onclick: move |_| {
                                                if let Some(cb) = on_navigate {
                                                    cb.call(());
                                                }
                                            },
                                            span { "{item.title}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
