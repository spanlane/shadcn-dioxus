use dioxus::prelude::*;

use crate::components::{DocPageHeader, DocPageShell, DocsPager, PageHead};
use crate::docs_data::{
    COMPONENTS_INDEX_RAW_MD, DocPage, PAGES_NEW, TocEntry, component_docs, prev_next_for_path,
};

#[component]
fn ComponentsList(components: Vec<&'static DocPage>, show_new_indicator: bool) -> Element {
    if components.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            "data-not-typeset": "",
            class: "mt-8 grid grid-cols-2 gap-4 md:grid-cols-3 md:gap-x-8 lg:gap-x-16 lg:gap-y-6 xl:gap-x-20",
            for comp in components.iter() {
                {
                    let is_new = show_new_indicator && PAGES_NEW.contains(&comp.path);
                    rsx! {
                        Link {
                            key: "{comp.path}",
                            to: comp.path,
                            class: "inline-flex items-center gap-2 text-lg font-medium underline-offset-4 hover:underline md:text-base",
                            "{comp.title}"
                            if is_new {
                                span { class: "sr-only", "New" }
                                span {
                                    "aria-hidden": "true",
                                    class: "flex size-2 rounded-full bg-blue-500",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Plain-link directory listing all documented shadcn-dioxus components at `/docs/components`.
#[component]
pub fn ComponentsIndex() -> Element {
    let components: Vec<&'static DocPage> = component_docs().collect();
    let new_components: Vec<&'static DocPage> = components
        .iter()
        .copied()
        .filter(|comp| PAGES_NEW.contains(&comp.path))
        .collect();

    let mut toc = Vec::new();
    if !new_components.is_empty() {
        toc.push(TocEntry {
            id: "new-components",
            text: "New Components",
            level: 2,
        });
    }
    toc.push(TocEntry {
        id: "all-components",
        text: "All Components",
        level: 2,
    });

    let (prev_item, next_item) = prev_next_for_path("/docs/components");
    let prev = prev_item.map(|item| (item.title, item.path));
    let next = next_item.map(|item| (item.title, item.path));

    let description = "Here you can find all the components available in the library. We are working on adding more components.";

    rsx! {
        PageHead {
            title: "Components — shadcn-dioxus".to_string(),
            description: description.to_string(),
            canonical_path: Some("/docs/components".to_string()),
        }
        DocPageShell {
            toc,
            DocPageHeader {
                title: "Components".to_string(),
                description: description.to_string(),
                raw_md: COMPONENTS_INDEX_RAW_MD.to_string(),
                page_path: "/docs/components".to_string(),
                prev,
                next,
            }
            div {
                class: "typeset w-full flex-1 pb-16 sm:pb-0",
                if components.is_empty() {
                    div {
                        class: "rounded-lg border border-border bg-card p-8 text-center text-sm text-muted-foreground",
                        "No components have been documented yet."
                    }
                } else {
                    if !new_components.is_empty() {
                        h2 {
                            id: "new-components",
                            a {
                                class: "group no-underline",
                                href: "#new-components",
                                span { class: "underline-offset-4 group-hover:underline", "New Components" }
                                span {
                                    "aria-hidden": "true",
                                    class: "ml-2 text-muted-foreground opacity-0 group-hover:opacity-100",
                                    "#"
                                }
                            }
                        }
                        ComponentsList {
                            components: new_components,
                            show_new_indicator: false,
                        }
                    }
                    h2 {
                        id: "all-components",
                        a {
                            class: "group no-underline",
                            href: "#all-components",
                            span { class: "underline-offset-4 group-hover:underline", "All Components" }
                            span {
                                "aria-hidden": "true",
                                class: "ml-2 text-muted-foreground opacity-0 group-hover:opacity-100",
                                "#"
                            }
                        }
                    }
                    ComponentsList {
                        components,
                        show_new_indicator: true,
                    }
                }
            }
            DocsPager {
                prev,
                next,
            }
        }
    }
}
