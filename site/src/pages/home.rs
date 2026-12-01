use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronRight;

use crate::components::{ComponentPreview, PageHead, SiteHeader};
use crate::docs_data::SHADCN_DIOXUS_VERSION;
use crate::routes::Route;

/// Landing page for shadcn-dioxus.
#[component]
pub fn Home() -> Element {
    rsx! {
        PageHead {
            title: "shadcn-dioxus — Accessible, copy-paste UI components for Dioxus".to_string(),
            description: "Beautifully designed, accessible UI components for Dioxus built with Monoxus primitives and Tailwind CSS v4. Copy, paste, and own your component code.".to_string(),
            canonical_path: Some("/".to_string()),
        }
        div {
            class: "min-h-screen bg-background text-foreground",
            SiteHeader {}

            main {
                class: "mx-auto max-w-[1440px] px-4 sm:px-6 lg:px-8",

                // Hero
                section {
                    class: "mx-auto max-w-3xl pt-16 pb-14 text-center sm:pt-24 sm:pb-18",
                    div {
                        class: "mb-6 inline-flex items-center gap-2 rounded-full border border-border bg-muted/70 px-3 py-1 text-xs font-medium text-muted-foreground",
                        span { class: "h-1.5 w-1.5 rounded-full bg-foreground" }
                        span { "v{SHADCN_DIOXUS_VERSION} · Built on Dioxus 0.8, Monoxus & Tailwind v4" }
                    }
                    h1 {
                        class: "text-4xl font-semibold tracking-tight text-foreground sm:text-6xl",
                        "Build your Dioxus component library."
                    }
                    p {
                        class: "mx-auto mt-5 max-w-2xl text-base leading-7 text-muted-foreground sm:text-lg",
                        "Accessible, customizable UI components in Rust that you can copy and paste into your Dioxus apps. Powered by Monoxus headless primitives and OKLCH Tailwind v4 tokens."
                    }
                    div {
                        class: "mt-8 flex flex-wrap items-center justify-center gap-3",
                        Link {
                            to: Route::DocPageView { slug: vec!["installation".to_string()] },
                            class: "inline-flex h-11 items-center gap-2 rounded-md bg-primary px-5 text-sm font-semibold text-primary-foreground shadow-sm transition-opacity hover:opacity-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            span { "Get Started" }
                            ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
                        }
                        Link {
                            to: Route::ComponentsIndex {},
                            class: "inline-flex h-11 items-center gap-2 rounded-md border border-input bg-card px-5 text-sm font-medium text-foreground shadow-xs transition-colors hover:bg-accent hover:text-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Browse Components"
                        }
                    }
                }

                // Live Preview Spotlight
                section {
                    aria_label: "Interactive component preview",
                    class: "mx-auto max-w-3xl",
                    ComponentPreview {
                        name: "button-demo".to_string(),
                        description: Some("Live Button component rendered with shadcn-dioxus tokens.".to_string()),
                    }
                }

                // 3 Value-Prop Cards
                section {
                    aria_label: "Core principles",
                    class: "mt-16 grid grid-cols-1 gap-5 md:grid-cols-3",
                    ValuePropCard {
                        title: "Open Code Ownership".to_string(),
                        description: "Install components directly into your crate via the CLI or copy the source manually. Every line of RSX and Tailwind stays under your control.".to_string(),
                    }
                    ValuePropCard {
                        title: "Accessible by Default".to_string(),
                        description: "Backed by Monoxus headless primitives for WAI-ARIA roles, keyboard navigation, focus trapping, and outside-dismiss behavior.".to_string(),
                    }
                    ValuePropCard {
                        title: "Static Registry & Styles".to_string(),
                        description: "Consistent OKLCH theme tokens, dark mode support, and a static JSON registry ready for Web, Fullstack, and Native Dioxus targets.".to_string(),
                    }
                }
            }

            // Footer
            footer {
                class: "mt-24 border-t border-border",
                div {
                    class: "mx-auto flex max-w-[1440px] flex-col items-center justify-between gap-4 px-4 py-8 text-xs text-muted-foreground sm:flex-row sm:px-6 lg:px-8",
                    div {
                        class: "font-medium text-foreground",
                        "shadcn-dioxus.com"
                    }
                    div {
                        class: "flex items-center gap-6",
                        a {
                            href: "/llms.txt",
                            class: "transition-colors hover:text-foreground",
                            "LLMs"
                        }
                        a {
                            href: "/r/index.json",
                            class: "transition-colors hover:text-foreground",
                            "Registry"
                        }
                        a {
                            href: "https://github.com/techton7/shadcn-dioxus",
                            target: "_blank",
                            rel: "noreferrer",
                            class: "transition-colors hover:text-foreground",
                            "GitHub"
                        }
                    }
                }
            }
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
        }
    }
}

#[component]
fn ValuePropCard(title: String, description: String) -> Element {
    rsx! {
        div {
            class: "rounded-lg border border-border bg-card p-6 shadow-xs",
            h3 {
                class: "text-base font-semibold tracking-tight text-foreground",
                "{title}"
            }
            p {
                class: "mt-2 text-sm leading-6 text-muted-foreground",
                "{description}"
            }
        }
    }
}
