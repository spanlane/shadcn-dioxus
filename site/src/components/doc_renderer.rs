use dioxus::prelude::*;
use shadcn_dioxus::cn;

use crate::components::callout::Callout;
use crate::components::code_block::{CodeBlock, CodeTabs};
use crate::components::component_preview::ComponentPreview;
use crate::components::component_source::ComponentSource;
use crate::docs_data::DocBlock;

const BASE_STEPS_CLASS: &str =
    "steps mb-12 [counter-reset:step] md:ms-4 md:border-s md:ps-8 [&>h3]:step";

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
                DocBlock::Paragraph(html) => rsx! {
                    p {
                        key: "p-{idx}",
                        dangerous_inner_html: "{html}",
                    }
                },
                DocBlock::Heading { level, id, html } => match level {
                    1 => rsx! { h1 { key: "h1-{idx}-{id}", id: "{id}", dangerous_inner_html: "{html}" } },
                    2 => rsx! { h2 { key: "h2-{idx}-{id}", id: "{id}", dangerous_inner_html: "{html}" } },
                    3 => rsx! { h3 { key: "h3-{idx}-{id}", id: "{id}", dangerous_inner_html: "{html}" } },
                    4 => rsx! { h4 { key: "h4-{idx}-{id}", id: "{id}", dangerous_inner_html: "{html}" } },
                    5 => rsx! { h5 { key: "h5-{idx}-{id}", id: "{id}", dangerous_inner_html: "{html}" } },
                    _ => rsx! { h6 { key: "h6-{idx}-{id}", id: "{id}", dangerous_inner_html: "{html}" } },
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
                    preview_class,
                    class,
                    direction,
                    preview_type,
                } => rsx! {
                    ComponentPreview {
                        key: "preview-{idx}-{name}",
                        name: (*name).to_string(),
                        description: (*description).to_string(),
                        align: (*align).to_string(),
                        hide_code: *hide_code,
                        chrome_less_on_mobile: *chrome_less_on_mobile,
                        caption: caption.map(str::to_string),
                        preview_class: preview_class.map(str::to_string),
                        class: class.map(str::to_string),
                        direction: (*direction).to_string(),
                        preview_type: (*preview_type).to_string(),
                    }
                },
                DocBlock::ComponentSource {
                    name,
                    src,
                    title,
                    collapsible,
                    language,
                    max_lines,
                    class,
                } => rsx! {
                    ComponentSource {
                        key: "source-{idx}-{name}",
                        name: (*name).to_string(),
                        src: src.map(str::to_string),
                        title: (*title).to_string(),
                        collapsible: *collapsible,
                        language: (*language).to_string(),
                        max_lines: *max_lines,
                        class: class.map(str::to_string),
                    }
                },
                DocBlock::Callout {
                    kind,
                    title,
                    class,
                    icon,
                    blocks: inner,
                } => rsx! {
                    Callout {
                        key: "callout-{idx}-{kind}",
                        kind: (*kind).to_string(),
                        title: title.map(str::to_string),
                        class: class.map(str::to_string),
                        icon: icon.map(str::to_string),
                        blocks: *inner,
                    }
                },
                DocBlock::Steps {
                    class,
                    blocks: inner,
                } => {
                    let steps_class = cn([BASE_STEPS_CLASS, class.unwrap_or("")]);
                    rsx! {
                        div {
                            key: "steps-{idx}",
                            class: "{steps_class}",
                            DocRenderer {
                                blocks: *inner,
                            }
                        }
                    }
                }
            }
        }
    }
}
