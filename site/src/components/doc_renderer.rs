use dioxus::prelude::*;

use crate::components::{Callout, ComponentPreview, ComponentSource};
use crate::docs_data::DocBlock;

/// Recursively renders compiled [`DocBlock`] slices emitted by `site/build.rs`.
#[component]
pub fn DocRenderer(blocks: &'static [DocBlock]) -> Element {
    rsx! {
        div {
            class: "space-y-2",
            for (idx, block) in blocks.iter().enumerate() {
                match block {
                    DocBlock::Html(html) => rsx! {
                        div {
                            key: "html-{idx}",
                            class: "prose-shadcn",
                            dangerous_inner_html: "{html}",
                        }
                    },
                    DocBlock::ComponentPreview { name, description } => rsx! {
                        ComponentPreview {
                            key: "preview-{idx}-{name}",
                            name: (*name).to_string(),
                            description: description.map(str::to_string),
                        }
                    },
                    DocBlock::ComponentSource { name, title } => rsx! {
                        ComponentSource {
                            key: "source-{idx}-{name}",
                            name: (*name).to_string(),
                            title: title.map(str::to_string),
                        }
                    },
                    DocBlock::Callout { kind, html } => rsx! {
                        Callout {
                            key: "callout-{idx}-{kind}",
                            kind: (*kind).to_string(),
                            html: (*html).to_string(),
                        }
                    },
                    DocBlock::Steps(inner) => rsx! {
                        div {
                            key: "steps-{idx}",
                            class: "my-6 ml-3 border-l-2 border-border pl-6 [counter-reset:step]",
                            for (step_idx, step_block) in inner.iter().enumerate() {
                                div {
                                    key: "step-{idx}-{step_idx}",
                                    class: "relative pb-4 last:pb-0",
                                    DocRenderer {
                                        blocks: std::slice::from_ref(step_block),
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}
