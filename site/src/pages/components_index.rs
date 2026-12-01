use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowRight;

use crate::components::{DocPageShell, PageHead};
use crate::docs_data::component_docs;

/// Flat card grid listing all documented shadcn-dioxus components at `/docs/components`.
#[component]
pub fn ComponentsIndex() -> Element {
    let components: Vec<_> = component_docs().collect();

    rsx! {
        PageHead {
            title: "Components — shadcn-dioxus".to_string(),
            description: "Browse all accessible, copy-paste UI components available in shadcn-dioxus.".to_string(),
            canonical_path: Some("/docs/components".to_string()),
        }
        DocPageShell {
            toc: Vec::new(),
            current_path: "/docs/components".to_string(),
            header {
                class: "mb-8 space-y-2 border-b border-border pb-6",
                h1 {
                    class: "text-3xl font-semibold tracking-tight text-foreground sm:text-4xl",
                    "Components"
                }
                p {
                    class: "text-base leading-7 text-muted-foreground sm:text-lg",
                    "Accessible, customizable Dioxus components styled with Tailwind CSS v4 and backed by Monoxus."
                }
            }

            if components.is_empty() {
                div {
                    class: "rounded-lg border border-border bg-card p-8 text-center text-sm text-muted-foreground",
                    "No components have been documented yet."
                }
            } else {
                div {
                    class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                    for comp in components.iter() {
                        Link {
                            key: "{comp.path}",
                            to: comp.path,
                            class: "group flex flex-col justify-between rounded-lg border border-border bg-card p-5 shadow-xs transition-colors hover:bg-accent/50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            div {
                                class: "space-y-1.5",
                                div {
                                    class: "flex items-center justify-between gap-2",
                                    h2 {
                                        class: "text-base font-semibold tracking-tight text-foreground",
                                        "{comp.title}"
                                    }
                                    ArrowRight {
                                        class: "h-4 w-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 group-hover:text-foreground",
                                        "aria-hidden": "true",
                                    }
                                }
                                p {
                                    class: "line-clamp-2 text-sm leading-6 text-muted-foreground",
                                    "{comp.description}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
