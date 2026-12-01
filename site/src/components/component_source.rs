use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy, FileCode};
use monoxus::scroll_area::{
    Orientation, ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaType,
    ScrollAreaViewport,
};

use crate::components::doc_page_header::schedule_copied_reset;
use crate::docs_data::{component_source, highlighted_component_source};
use crate::theme::copy_to_clipboard;

/// Standalone copyable syntax-highlighted component source block for `<ComponentSource />`.
#[component]
pub fn ComponentSource(name: String, #[props(default)] title: Option<String>) -> Element {
    let mut copied = use_signal(|| false);
    let raw_source = component_source(&name);
    let highlighted = highlighted_component_source(&name);
    let heading = title
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| format!("src/components/ui/{name}.rs"));

    rsx! {
        div {
            class: "my-6 overflow-hidden rounded-lg border border-border bg-card shadow-xs",
            div {
                class: "flex items-center justify-between gap-2 border-b border-border bg-muted/40 px-4 py-2.5",
                div {
                    class: "flex min-w-0 items-center gap-2 text-xs font-medium text-muted-foreground",
                    FileCode { class: "h-3.5 w-3.5 shrink-0", "aria-hidden": "true" }
                    span { class: "truncate font-mono text-foreground", "{heading}" }
                }
                if let Some(raw) = raw_source {
                    button {
                        r#type: "button",
                        onclick: move |_| {
                            copy_to_clipboard(raw);
                            copied.set(true);
                            schedule_copied_reset(copied);
                        },
                        class: "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-md border border-input bg-background px-2.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        if copied() {
                            Check { class: "h-3.5 w-3.5 text-foreground", "aria-hidden": "true" }
                            span { "Copied" }
                        } else {
                            Copy { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                            span { "Copy" }
                        }
                    }
                }
            }

            if let Some(html) = highlighted {
                ScrollAreaRoot {
                    r#type: ScrollAreaType::Hover,
                    class: "w-full bg-muted/20",
                    ScrollAreaViewport {
                        class: "max-h-[480px] w-full overscroll-contain focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring",
                        pre {
                            class: "code-block-scroll p-4 font-mono text-[13px] leading-relaxed text-foreground",
                            code {
                                dangerous_inner_html: "{html}",
                            }
                        }
                    }
                    ScrollAreaScrollbar {
                        orientation: Orientation::Horizontal,
                        class: "flex h-2.5 touch-none select-none p-0.5 opacity-0 transition-opacity duration-150 data-[state=visible]:opacity-100",
                        ScrollAreaThumb {
                            class: "relative flex-1 rounded-full bg-border hover:bg-muted-foreground/60",
                        }
                    }
                }
            } else {
                div {
                    class: "p-4 text-sm text-muted-foreground",
                    "Source file for "
                    code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground", "{name}" }
                    " is not available yet."
                }
            }
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
        }
    }
}
