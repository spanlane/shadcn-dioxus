use dioxus::prelude::*;

use crate::components::code_block::CodeBlock;
use crate::docs_data::{component_source, highlighted_component_source};

/// Standalone copyable syntax-highlighted component source block for `<ComponentSource />`.
#[component]
pub fn ComponentSource(
    name: String,
    #[props(default)] title: String,
    #[props(default = true)] collapsible: bool,
    #[props(default = "rust".to_string())] language: String,
) -> Element {
    let raw_source = component_source(&name);
    let highlighted = highlighted_component_source(&name);
    let resolved_title = if title.trim().is_empty() {
        None
    } else {
        Some(title)
    };

    if let (Some(raw), Some(html)) = (raw_source, highlighted) {
        rsx! {
            CodeBlock {
                lang: language,
                title: resolved_title,
                show_line_numbers: true,
                collapsible: collapsible,
                raw: raw.to_string(),
                highlighted: html.to_string(),
            }
        }
    } else {
        rsx! {
            div {
                class: "my-6 rounded-2xl border border-border bg-code p-4 text-sm text-muted-foreground",
                "Source file for "
                code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground", "{name}" }
                " is not available yet."
            }
        }
    }
}
