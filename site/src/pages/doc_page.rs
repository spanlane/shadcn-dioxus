use dioxus::prelude::*;

use crate::components::{DocPageHeader, DocPageShell, DocRenderer, DocsPager, PageHead};
use crate::docs_data::{doc_by_slug, prev_next_for_path};
use crate::routes::Route;

/// Redirects `/docs` to `/docs/installation` on client navigation.
#[component]
pub fn DocsIndex() -> Element {
    let navigator = use_navigator();

    use_effect(move || {
        navigator.replace(Route::DocPageView {
            slug: vec!["installation".to_string()],
        });
    });

    rsx! {}
}

/// Renders any documentation or component page matched by `/docs/:..slug`.
#[component]
pub fn DocPageView(slug: Vec<String>) -> Element {
    let joined = slug.join("/");
    let current_path = if joined.is_empty() {
        "/docs".to_string()
    } else {
        format!("/docs/{joined}")
    };

    let Some(doc) = doc_by_slug(&joined) else {
        return rsx! {
            PageHead {
                title: "Document Not Found — shadcn-dioxus".to_string(),
                description: format!("No documentation page matched {current_path}."),
                robots: Some("noindex, follow".to_string()),
            }
            DocPageShell {
                toc: Vec::new(),
                div {
                    class: "rounded-lg border border-border bg-card p-8 text-center shadow-xs",
                    h1 { class: "text-2xl font-semibold text-foreground", "Document not found" }
                    p {
                        class: "mt-2 text-sm text-muted-foreground",
                        "No documentation page matched "
                        code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground", "{current_path}" }
                        "."
                    }
                    div {
                        class: "mt-5 flex flex-wrap items-center justify-center gap-3",
                        Link {
                            to: Route::DocPageView { slug: vec!["installation".to_string()] },
                            class: "inline-flex h-9 items-center rounded-md bg-primary px-4 text-xs font-semibold text-primary-foreground hover:opacity-90",
                            "Go to Installation"
                        }
                        Link {
                            to: Route::ComponentsIndex {},
                            class: "inline-flex h-9 items-center rounded-md border border-input bg-background px-4 text-xs font-medium text-foreground hover:bg-accent",
                            "Browse Components"
                        }
                    }
                }
            }
        };
    };

    let (prev_item, next_item) = prev_next_for_path(doc.path);
    let prev = prev_item.map(|item| (item.title, item.path));
    let next = next_item.map(|item| (item.title, item.path));

    rsx! {
        PageHead {
            title: format!("{} — shadcn-dioxus", doc.title),
            description: doc.description.to_string(),
            canonical_path: Some(doc.path.to_string()),
        }
        DocPageShell {
            toc: doc.toc.to_vec(),
            DocPageHeader {
                title: doc.title.to_string(),
                description: doc.description.to_string(),
                raw_md: doc.raw_md.to_string(),
                page_path: doc.path.to_string(),
                doc_url: doc.doc_url,
                api_url: doc.api_url,
                prev,
                next,
            }
            div {
                class: "typeset w-full flex-1 pb-16 *:data-[slot=alert]:first:mt-0 sm:pb-0",
                DocRenderer {
                    blocks: doc.blocks,
                }
            }
            DocsPager {
                prev,
                next,
            }
        }
    }
}
