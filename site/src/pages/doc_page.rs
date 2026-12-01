use dioxus::prelude::*;

use crate::components::{DocPageHeader, DocPageShell, DocRenderer, PageHead};
use crate::docs_data::doc_by_slug;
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
                current_path: current_path.clone(),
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

    let source_url = if doc.is_component {
        let name = doc
            .slug
            .strip_prefix("components/")
            .unwrap_or(doc.slug);
        Some(format!(
            "https://github.com/techton7/shadcn-dioxus/blob/main/src/{name}.rs"
        ))
    } else {
        None
    };

    rsx! {
        PageHead {
            title: format!("{} — shadcn-dioxus", doc.title),
            description: doc.description.to_string(),
            canonical_path: Some(doc.path.to_string()),
        }
        DocPageShell {
            toc: doc.toc.to_vec(),
            current_path: doc.path.to_string(),
            DocPageHeader {
                title: doc.title.to_string(),
                description: doc.description.to_string(),
                markdown_content: doc.raw_md.to_string(),
                source_url,
            }
            DocRenderer {
                blocks: doc.blocks,
            }
        }
    }
}
