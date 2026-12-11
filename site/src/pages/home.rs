use dioxus::prelude::*;
use monoxus::MonoxusConfig;
use monoxus::foundation::overlay::PortalHost;
use shadcn_dioxus::{ButtonSize, ButtonVariant, button_variants};

use crate::components::{
    Announcement, CardsDemo, PageActions, PageHead, PageHeader, PageHeaderDescription,
    PageHeaderHeading,
};
use crate::design_system::ExtraStyleSheet;
use crate::routes::Route;

/// Landing page for shadcn-dioxus.
#[component]
pub fn Home() -> Element {
    let primary_cta_class = button_variants(
        ButtonVariant::Default,
        ButtonSize::Default,
        Some("h-[35px]"),
    );
    let secondary_cta_class =
        button_variants(ButtonVariant::Secondary, ButtonSize::Default, None);

    rsx! {
        PageHead {
            title: "shadcn-dioxus — Accessible, copy-paste UI components for Dioxus".to_string(),
            description: "Beautifully designed, accessible UI components for Dioxus built with Monoxus primitives and Tailwind CSS v4. Copy, paste, and own your component code.".to_string(),
            canonical_path: Some("/".to_string()),
        }
        ExtraStyleSheet { style: "luma".to_string() }
        ExtraStyleSheet { style: "rhea".to_string() }
        div {
            class: "flex flex-1 flex-col",
            PageHeader {
                class: "md:**:[.container]:pb-8 lg:**:[.container]:pb-12",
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
            div {
                class: "container-wrapper flex-1 p-0",
                div {
                    class: "container overflow-hidden md:px-0 lg:max-w-none",
                    section {
                        class: "block",
                        div {
                            class: "style-rhea theme-neutral",
                            MonoxusConfig {
                                default_portal_to: Some(PortalHost::named("cards-demo-portal")),
                                CardsDemo {}
                            }
                        }
                    }
                }
            }
            div {
                id: "cards-demo-portal",
                class: "style-rhea theme-neutral",
            }
        }
    }
}
