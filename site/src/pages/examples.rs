use dioxus::prelude::*;

use crate::components::PageHead;
use crate::examples::{
    AuthenticationExample, DashboardExample, EXAMPLES, PlaygroundExample, RtlExample, TasksExample,
    find_example,
};
use crate::routes::Route;

/// Top navigation tab bar switching across all 5 full-page example showcases.
#[component]
pub fn ExamplesNav(active_slug: String) -> Element {
    rsx! {
        nav {
            aria_label: "Examples navigation",
            class: "flex items-center gap-1 overflow-x-auto border-b border-border pb-3",
            for item in EXAMPLES {
                {
                    let is_active = item.slug == active_slug;
                    let link_class = if is_active {
                        "inline-flex shrink-0 items-center gap-2 rounded-full bg-muted px-3.5 py-1.5 text-sm font-medium text-foreground transition-colors"
                    } else {
                        "inline-flex shrink-0 items-center gap-2 rounded-full px-3.5 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                    };
                    rsx! {
                        Link {
                            key: "{item.slug}",
                            to: Route::ExamplePage { slug: item.slug.to_string() },
                            class: "{link_class}",
                            "data-active": if is_active { "true" } else { "false" },
                            span { "{item.label}" }
                            if item.is_new {
                                span {
                                    class: "inline-flex items-center gap-1 text-[11px] font-medium text-primary",
                                    span {
                                        class: "size-1.5 rounded-full bg-primary",
                                        "aria-hidden": "true",
                                    }
                                    span { "New" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Default `/examples` route rendering the `"dashboard"` showcase.
#[component]
pub fn ExamplesIndex() -> Element {
    rsx! {
        ExamplePage { slug: "dashboard".to_string() }
    }
}

/// Interactive full-page showcase route at `/examples/:slug`.
#[component]
pub fn ExamplePage(slug: String) -> Element {
    let meta = find_example(&slug);
    let canonical = if slug == "dashboard" {
        "/examples".to_string()
    } else {
        format!("/examples/{}", meta.slug)
    };

    rsx! {
        PageHead {
            title: format!("{} Example — shadcn-dioxus", meta.title),
            description: meta.description.to_string(),
            canonical_path: Some(canonical),
        }
        div {
            class: "container-wrapper py-8",
            div {
                class: "container",
                div {
                    class: "min-w-0 space-y-6",
                    header {
                        class: "space-y-2",
                        h1 {
                            class: "text-3xl font-semibold tracking-tight text-foreground sm:text-4xl",
                            "Examples"
                        }
                        p {
                            class: "max-w-2xl text-sm leading-6 text-muted-foreground sm:text-base",
                            "Full-page interactive applications built with copy-own shadcn-dioxus primitives, pure-Rust DataTable, SVG charts, and RTL direction support."
                        }
                    }

                    ExamplesNav { active_slug: meta.slug.to_string() }

                    section {
                        aria_label: "{meta.title} showcase",
                        class: "min-w-0",
                        match meta.slug {
                            "tasks" => rsx! { TasksExample {} },
                            "playground" => rsx! { PlaygroundExample {} },
                            "authentication" => rsx! { AuthenticationExample {} },
                            "rtl" => rsx! { RtlExample {} },
                            _ => rsx! { DashboardExample {} },
                        }
                    }
                    {()}
                }
            }
        }
    }
}
