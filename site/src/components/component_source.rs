use dioxus::prelude::*;

use crate::components::code_block::CodeBlock;
use crate::docs_data::{
    component_source, demo_source, file_source, highlighted_component_source, highlighted_demo,
    highlighted_file_source,
};

fn truncate_source_lines(raw: &str, max_lines: Option<usize>) -> String {
    match max_lines {
        Some(n) if n > 0 => raw.lines().take(n).collect::<Vec<_>>().join("\n"),
        _ => raw.to_string(),
    }
}

fn truncate_highlighted_lines(html: &str, max_lines: Option<usize>) -> String {
    match max_lines {
        Some(n) if n > 0 => {
            let mut out = html
                .strip_suffix('\n')
                .unwrap_or(html)
                .split('\n')
                .take(n)
                .collect::<Vec<_>>()
                .join("\n");
            if !out.is_empty() {
                out.push('\n');
            }
            out
        }
        _ => html.to_string(),
    }
}

/// Standalone copyable syntax-highlighted component source block for `<ComponentSource />`.
#[component]
pub fn ComponentSource(
    #[props(default)] name: String,
    #[props(default)] src: Option<String>,
    #[props(default)] title: String,
    #[props(default = true)] collapsible: bool,
    #[props(default = "rust".to_string())] language: String,
    #[props(default)] max_lines: Option<usize>,
    #[props(default)] class: Option<String>,
) -> Element {
    let resolved_src = src.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let (raw_source, highlighted) = if let Some(path) = resolved_src {
        (file_source(path), highlighted_file_source(path))
    } else {
        let raw = component_source(&name).or_else(|| demo_source(&name));
        let html = highlighted_component_source(&name).or_else(|| highlighted_demo(&name));
        (raw, html)
    };

    let resolved_title = if title.trim().is_empty() {
        None
    } else {
        Some(title)
    };
    let display_label = resolved_src.unwrap_or(name.as_str());

    if let (Some(raw), Some(html)) = (raw_source, highlighted) {
        rsx! {
            CodeBlock {
                lang: language,
                title: resolved_title,
                show_line_numbers: true,
                collapsible: collapsible,
                class: class,
                figure_class: Some("[&>pre]:max-h-96".to_string()),
                raw: truncate_source_lines(raw, max_lines),
                highlighted: truncate_highlighted_lines(html, max_lines),
            }
        }
    } else {
        rsx! {
            div {
                class: "my-6 rounded-2xl border border-border bg-code p-4 text-sm text-muted-foreground",
                "Source file for "
                code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground", "{display_label}" }
                " is not available yet."
            }
        }
    }
}
