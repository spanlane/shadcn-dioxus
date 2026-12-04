use dioxus::prelude::*;
use shadcn_dioxus::{ButtonSize, ButtonVariant, button_variants, cn};

use crate::routes::Route;

fn normalize_route_path(raw: &str) -> &str {
    let without_query_or_hash = raw.split(['?', '#']).next().unwrap_or(raw);
    without_query_or_hash.trim_end_matches('/')
}

/// Primary desktop navigation bar in the site header.
#[component]
pub fn MainNav(#[props(default, into)] class: Option<String>) -> Element {
    let route = use_route::<Route>();
    let raw_route = route.to_string();
    let current_path = normalize_route_path(&raw_route);

    let is_components =
        current_path == "/docs/components" || current_path.starts_with("/docs/components/");
    let is_home = current_path.is_empty();
    let is_docs =
        (current_path == "/docs" || current_path.starts_with("/docs/")) && !is_components;
    let is_blocks = current_path == "/blocks" || current_path.starts_with("/blocks/");
    let is_charts = current_path == "/charts" || current_path.starts_with("/charts/");
    let is_typeset = current_path == "/typeset";
    let is_create = current_path == "/create";

    let nav_class = cn(["items-center gap-0", class.as_deref().unwrap_or("")]);
    let nav_link_class = button_variants(
        ButtonVariant::Ghost,
        ButtonSize::Sm,
        Some(
            "relative h-8 items-center gap-1.5 rounded-md border-0 px-2.5 text-sm font-medium text-black hover:bg-accent hover:text-accent-foreground active:translate-y-0 dark:text-white dark:hover:bg-accent/50 dark:hover:text-accent-foreground data-[active=true]:text-primary",
        ),
    );

    rsx! {
        nav {
            aria_label: "Primary",
            class: "{nav_class}",
            Link {
                to: Route::Home {},
                class: "{nav_link_class}",
                "data-slot": "button",
                "data-active": if is_home { "true" } else { "false" },
                "Home"
            }
            Link {
                to: Route::DocPageView { slug: vec!["installation".to_string()] },
                class: "{nav_link_class}",
                "data-slot": "button",
                "data-active": if is_docs { "true" } else { "false" },
                "Docs"
            }
            Link {
                to: Route::ComponentsIndex {},
                class: "{nav_link_class}",
                "data-slot": "button",
                "data-active": if is_components { "true" } else { "false" },
                "Components"
            }
            Link {
                to: Route::BlocksIndex {},
                class: "{nav_link_class}",
                "data-slot": "button",
                "data-active": if is_blocks { "true" } else { "false" },
                "Blocks"
            }
            Link {
                to: Route::ChartsCategory { chart_type: "area".to_string() },
                class: "{nav_link_class}",
                "data-slot": "button",
                "data-active": if is_charts { "true" } else { "false" },
                "Charts"
            }
            Link {
                to: Route::Typeset {},
                class: "{nav_link_class}",
                "data-slot": "button",
                "data-active": if is_typeset { "true" } else { "false" },
                "Typeset"
            }
            Link {
                to: Route::Create {},
                class: "{nav_link_class}",
                "data-slot": "button",
                "data-active": if is_create { "true" } else { "false" },
                "Create"
            }
        }
    }
}
