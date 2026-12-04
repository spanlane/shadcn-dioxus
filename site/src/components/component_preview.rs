use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant};

use crate::components::code_block::CodeBlock;
use crate::demos::{demo_source, render_demo};
use crate::docs_data::highlighted_demo;

fn escape_and_wrap_lines(raw: &str) -> String {
    let trimmed = raw.strip_suffix('\n').unwrap_or(raw);
    let mut out = String::with_capacity(trimmed.len() + 256);
    for line in trimmed.split('\n') {
        out.push_str("<span data-line=\"\">");
        if line.is_empty() {
            out.push(' ');
        } else {
            for ch in line.chars() {
                match ch {
                    '&' => out.push_str("&amp;"),
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '"' => out.push_str("&quot;"),
                    '\'' => out.push_str("&#39;"),
                    c => out.push(c),
                }
            }
        }
        out.push_str("</span>\n");
    }
    out
}

/// Interactive component showcase with stacked preview pane and inline `View Code` reveal.
#[component]
pub fn ComponentPreview(
    name: String,
    #[props(default)] description: String,
    #[props(default = "center".to_string())] align: String,
    #[props(default)] hide_code: bool,
    #[props(default)] chrome_less_on_mobile: bool,
    #[props(default)] caption: Option<String>,
) -> Element {
    let mut last_name = use_signal(|| name.clone());
    let mut code_visible = use_signal(|| false);

    if *last_name.peek() != name {
        last_name.set(name.clone());
        code_visible.set(false);
    }

    let _ = &description;
    let is_code_visible = code_visible();
    let raw_demo = demo_source(&name);
    let demo_html = highlighted_demo(&name);
    let caption_text = caption.filter(|c| !c.trim().is_empty());

    rsx! {
        div {
            "data-slot": "component-preview",
            "data-not-typeset": "",
            class: "group relative mt-4 mb-12 flex flex-col overflow-hidden rounded-2xl border",
            div {
                "data-slot": "preview",
                div {
                    "data-align": "{align}",
                    "data-chromeless": "{chrome_less_on_mobile}",
                    class: "preview relative flex min-h-72 w-full justify-center p-10 data-[align=center]:items-center data-[align=end]:items-start data-[align=start]:items-start data-[chromeless=true]:h-auto data-[chromeless=true]:p-0 sm:data-[align=end]:items-end",
                    for _ in std::iter::once(&name) {
                        div {
                            key: "{name}",
                            class: "contents",
                            {render_demo(&name)}
                        }
                    }
                }
            }
            if let Some(cap) = caption_text {
                div {
                    class: "border-t border-border px-4 py-2 text-center text-xs text-muted-foreground",
                    "{cap}"
                }
            }
            if !hide_code {
                if let Some(raw) = raw_demo {
                    div {
                        "data-slot": "code",
                        "data-code-visible": if is_code_visible { "true" } else { "false" },
                        class: "relative overflow-hidden **:data-[slot=copy-button]:right-4 **:data-[slot=copy-button]:hidden data-[code-visible=true]:**:data-[slot=copy-button]:flex [&_[data-rehype-pretty-code-figure]]:m-0! [&_[data-rehype-pretty-code-figure]]:rounded-t-none [&_[data-rehype-pretty-code-figure]]:border-t [&_[data-rehype-pretty-code-figure]]:border-t-border data-[code-visible=false]:[&_[data-rehype-pretty-code-figure]]:max-h-28 data-[code-visible=false]:[&_[data-rehype-pretty-code-figure]]:overflow-hidden [&_pre]:max-h-72",
                        CodeBlock {
                            lang: "rust",
                            title: None,
                            show_line_numbers: false,
                            collapsible: false,
                            raw: raw.to_string(),
                            highlighted: demo_html
                                .map(str::to_string)
                                .unwrap_or_else(|| escape_and_wrap_lines(raw)),
                        }
                        if !is_code_visible {
                            div {
                                class: "absolute inset-0 flex items-center justify-center pb-4",
                                style: "background: linear-gradient(to top, var(--color-code), color-mix(in oklab, var(--color-code) 60%, transparent), transparent);",
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    class: "relative z-10 rounded-lg bg-background text-foreground shadow-none hover:bg-muted dark:bg-background dark:text-foreground dark:hover:bg-muted",
                                    on_click: move |_| code_visible.set(true),
                                    "View Code"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
