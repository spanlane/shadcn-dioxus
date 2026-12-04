use dioxus::prelude::*;

use crate::components::callout::Callout;
use crate::components::code_block::{CodeBlock, CodeTabs};
use crate::components::component_preview::ComponentPreview;
use crate::components::component_source::ComponentSource;
use crate::docs_data::DocBlock;

/// Recursively renders compiled [`DocBlock`] slices emitted by `site/build.rs`.
#[component]
pub fn DocRenderer(blocks: &'static [DocBlock]) -> Element {
    rsx! {
        for (idx, block) in blocks.iter().enumerate() {
            match block {
                DocBlock::Html(html) => rsx! {
                    div {
                        key: "html-{idx}",
                        style: "display: contents;",
                        dangerous_inner_html: "{html}",
                    }
                },
                DocBlock::CodeBlock {
                    lang,
                    title,
                    show_line_numbers,
                    collapsible,
                    raw,
                    highlighted,
                } => rsx! {
                    CodeBlock {
                        key: "code-{idx}-{lang}",
                        lang: (*lang).to_string(),
                        title: title.map(str::to_string),
                        show_line_numbers: *show_line_numbers,
                        collapsible: *collapsible,
                        raw: (*raw).to_string(),
                        highlighted: (*highlighted).to_string(),
                    }
                },
                DocBlock::CodeTabs { tabs } => rsx! {
                    CodeTabs {
                        key: "code-tabs-{idx}",
                        tabs: *tabs,
                    }
                },
                DocBlock::StepHeading { id, html } => rsx! {
                    h3 {
                        key: "step-heading-{idx}-{id}",
                        id: "{id}",
                        dangerous_inner_html: "{html}",
                    }
                },
                DocBlock::ComponentPreview {
                    name,
                    description,
                    align,
                    hide_code,
                    chrome_less_on_mobile,
                    caption,
                } => rsx! {
                    ComponentPreview {
                        key: "preview-{idx}-{name}",
                        name: (*name).to_string(),
                        description: (*description).to_string(),
                        align: (*align).to_string(),
                        hide_code: *hide_code,
                        chrome_less_on_mobile: *chrome_less_on_mobile,
                        caption: caption.map(str::to_string),
                    }
                },
                DocBlock::ComponentSource {
                    name,
                    title,
                    collapsible,
                    language,
                } => rsx! {
                    ComponentSource {
                        key: "source-{idx}-{name}",
                        name: (*name).to_string(),
                        title: (*title).to_string(),
                        collapsible: *collapsible,
                        language: (*language).to_string(),
                    }
                },
                DocBlock::Callout { kind, title, html } => rsx! {
                    Callout {
                        key: "callout-{idx}-{kind}",
                        kind: (*kind).to_string(),
                        title: title.map(str::to_string),
                        html: (*html).to_string(),
                    }
                },
                DocBlock::Steps(inner) => rsx! {
                    div {
                        key: "steps-{idx}",
                        class: "steps mb-12 [counter-reset:step] md:ms-4 md:border-s md:ps-8 [&>h3]:step",
                        DocRenderer {
                            blocks: *inner,
                        }
                    }
                },
            }
        }
    }
}
