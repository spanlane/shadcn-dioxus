use dioxus::prelude::*;
use shadcn_dioxus::{ScrollArea, ScrollAreaOrientation, cn};

use crate::routes::Route;

const EXAMPLE_LINK_CLASS: &str = "flex h-7 items-center justify-center gap-2 px-4 text-center text-base font-medium text-muted-foreground transition-colors hover:text-primary data-[active=true]:text-primary";

fn normalize_route_path(raw: &str) -> &str {
    let without_query_or_hash = raw.split(['?', '#']).next().unwrap_or(raw);
    without_query_or_hash.trim_end_matches('/')
}

/// Horizontal tab navigation bar for switching between showcase examples.
#[component]
pub fn ExamplesNav(#[props(default, into)] class: Option<String>) -> Element {
    let route = use_route::<Route>();
    let raw_route = route.to_string();
    let path = normalize_route_path(&raw_route);

    let is_examples_home = path.is_empty();
    let is_dashboard = path == "/examples" || path.starts_with("/examples/dashboard");
    let is_tasks = path.starts_with("/examples/tasks");
    let is_playground = path.starts_with("/examples/playground");
    let is_authentication = path.starts_with("/examples/authentication");
    let is_rtl = path.starts_with("/examples/rtl");

    let wrapper_class = cn(["flex items-center", class.as_deref().unwrap_or("")]);

    rsx! {
        div {
            class: "{wrapper_class}",
            ScrollArea {
                class: "max-w-[96%] md:max-w-[600px] lg:max-w-none",
                orientation: ScrollAreaOrientation::Both,
                scrollbar_x_class: "invisible",
                div {
                    class: "flex items-center",
                    Link {
                        to: Route::Home {},
                        class: EXAMPLE_LINK_CLASS,
                        "data-active": if is_examples_home { "true" } else { "false" },
                        "Examples"
                    }
                    Link {
                        to: Route::ExamplePage { slug: "dashboard".to_string() },
                        class: EXAMPLE_LINK_CLASS,
                        "data-active": if is_dashboard { "true" } else { "false" },
                        "Dashboard"
                    }
                    Link {
                        to: Route::ExamplePage { slug: "tasks".to_string() },
                        class: EXAMPLE_LINK_CLASS,
                        "data-active": if is_tasks { "true" } else { "false" },
                        "Tasks"
                    }
                    Link {
                        to: Route::ExamplePage { slug: "playground".to_string() },
                        class: EXAMPLE_LINK_CLASS,
                        "data-active": if is_playground { "true" } else { "false" },
                        "Playground"
                    }
                    Link {
                        to: Route::ExamplePage { slug: "authentication".to_string() },
                        class: EXAMPLE_LINK_CLASS,
                        "data-active": if is_authentication { "true" } else { "false" },
                        "Authentication"
                    }
                    Link {
                        to: Route::ExamplePage { slug: "rtl".to_string() },
                        class: EXAMPLE_LINK_CLASS,
                        "data-active": if is_rtl { "true" } else { "false" },
                        "RTL"
                        span {
                            class: "flex size-2 rounded-full bg-blue-500",
                            title: "New",
                        }
                    }
                }
            }
        }
    }
}
