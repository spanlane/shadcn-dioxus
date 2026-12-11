use dioxus::prelude::*;
use monoxus::MonoxusConfig;
use monoxus::foundation::overlay::PortalHost;
use shadcn_dioxus::{ButtonSize, ButtonVariant, button_variants};

use crate::components::{
    ActiveTheme, Announcement, ExamplesNav, PageActions, PageHead, PageHeader,
    PageHeaderDescription, PageHeaderHeading, PageNav, ThemeSelector,
};
use crate::design_system::{ExtraStyleSheet, normalize_style, use_design_system};
use crate::examples::{
    AuthenticationExample, DashboardExample, PlaygroundExample, RtlExample, TasksExample,
    find_example,
};
use crate::routes::Route;

/// Redirects `/examples` to `/examples/dashboard` on client navigation.
#[component]
pub fn ExamplesIndex() -> Element {
    let navigator = use_navigator();

    use_effect(move || {
        navigator.replace(Route::ExamplePage {
            slug: "dashboard".to_string(),
        });
    });

    rsx! {}
}

/// Interactive full-page showcase route at `/examples/:slug`.
#[component]
pub fn ExamplePage(slug: String) -> Element {
    let meta = find_example(&slug);
    let canonical = format!("/examples/{}", meta.slug);
    let primary_cta_class = button_variants(
        ButtonVariant::Default,
        ButtonSize::Default,
        Some("h-[35px]"),
    );
    let secondary_cta_class =
        button_variants(ButtonVariant::Secondary, ButtonSize::Default, None);

    let ds = use_design_system();
    let active_style = normalize_style(&ds.current().style);
    let portal_class = format!("style-{active_style} theme-container");

    rsx! {
        PageHead {
            title: format!("{} Example — shadcn-dioxus", meta.title),
            description: meta.description.to_string(),
            canonical_path: Some(canonical),
        }
        ExtraStyleSheet { style: "luma".to_string() }
        ActiveTheme {}
        div {
            class: "flex flex-1 flex-col",
            PageHeader {
                Announcement {}
                PageHeaderHeading {
                    class: "max-w-4xl",
                    "The Foundation for your Design System"
                }
                PageHeaderDescription {
                    "A set of beautifully designed Dioxus components that you can customize, extend, and build on. Start here then make it your own. Open Source. Open Code."
                }
                PageActions {
                    class: "style-luma",
                    Link {
                        to: Route::DocPageView {
                            slug: vec!["installation".to_string()],
                        },
                        class: "{primary_cta_class}",
                        "data-slot": "button",
                        "Get Started"
                    }
                    Link {
                        to: Route::ComponentsIndex {},
                        class: "{secondary_cta_class}",
                        "data-slot": "button",
                        "View Components"
                    }
                }
            }
            PageNav {
                id: "examples",
                class: "flex",
                ExamplesNav { class: "flex-1 overflow-hidden" }
                ThemeSelector { class: "mr-4 hidden md:flex" }
            }
            div {
                class: "container-wrapper flex flex-1 flex-col section-soft pb-6",
                div {
                    class: "container flex flex-1 scroll-mt-20 flex-col theme-container",
                    div {
                        class: "flex flex-col overflow-hidden rounded-lg border bg-background bg-clip-padding has-[[data-slot=rtl-components]]:overflow-visible has-[[data-slot=rtl-components]]:border-0 has-[[data-slot=rtl-components]]:bg-transparent md:flex-1 xl:rounded-xl",
                        MonoxusConfig {
                            default_portal_to: Some(PortalHost::named("examples-theme-portal")),
                            match meta.slug {
                                "tasks" => rsx! { TasksExample {} },
                                "playground" => rsx! { PlaygroundExample {} },
                                "authentication" => rsx! { AuthenticationExample {} },
                                "rtl" => rsx! { RtlExample {} },
                                _ => rsx! { DashboardExample {} },
                            }
                        }
                    }
                }
            }
            div {
                id: "examples-theme-portal",
                class: "{portal_class}",
            }
        }
    }
}
