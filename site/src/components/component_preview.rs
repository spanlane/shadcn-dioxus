use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy, Terminal};
use monoxus::scroll_area::{
    Orientation, ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaType,
    ScrollAreaViewport,
};
use monoxus::tabs::{TabsContent, TabsList, TabsRoot, TabsTrigger};

use crate::components::doc_page_header::schedule_copied_reset;
use crate::demos::{demo_filename, demo_source, render_demo};
use crate::docs_data::{component_source, highlighted_component_source, highlighted_demo};
use crate::theme::copy_to_clipboard;

/// Four-tab interactive component showcase (`Preview`, `Code`, `CLI`, `Manual`).
#[component]
pub fn ComponentPreview(name: String, #[props(default)] description: Option<String>) -> Element {
    let mut last_name = use_signal(|| name.clone());
    let mut active_tab = use_signal(|| "preview".to_string());
    let mut copied = use_signal(|| false);

    if *last_name.peek() != name {
        last_name.set(name.clone());
        active_tab.set("preview".to_string());
        copied.set(false);
    }

    let component_slug = name.strip_suffix("-demo").unwrap_or(&name).to_string();
    let cli_command = format!("shadcn-dioxus add {component_slug}");
    let filename = demo_filename(&name);
    let raw_demo = demo_source(&name);
    let demo_html = highlighted_demo(&name);
    let raw_component = component_source(&component_slug);
    let component_html = highlighted_component_source(&component_slug);

    let active_tab_val = active_tab();
    let copy_payload: Option<String> = match active_tab_val.as_str() {
        "code" => raw_demo.map(str::to_string),
        "cli" => Some(cli_command.clone()),
        "manual" => raw_component.map(str::to_string),
        _ => None,
    };

    rsx! {
        div {
            class: "my-6 overflow-hidden rounded-lg border border-border bg-card shadow-xs",
            TabsRoot {
                value: active_tab_val,
                on_value_change: move |next| {
                    active_tab.set(next);
                    copied.set(false);
                },
                div {
                    class: "flex flex-wrap items-center justify-between gap-2 border-b border-border bg-muted/40 px-3 py-2",
                    TabsList {
                        class: "inline-flex items-center gap-1 rounded-md bg-muted p-0.5",
                        TabsTrigger {
                            value: "preview",
                            class: "rounded-sm px-2.5 py-1 text-xs font-medium text-muted-foreground transition-colors data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Preview"
                        }
                        TabsTrigger {
                            value: "code",
                            class: "rounded-sm px-2.5 py-1 text-xs font-medium text-muted-foreground transition-colors data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Code"
                        }
                        TabsTrigger {
                            value: "cli",
                            class: "rounded-sm px-2.5 py-1 text-xs font-medium text-muted-foreground transition-colors data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "CLI"
                        }
                        TabsTrigger {
                            value: "manual",
                            class: "rounded-sm px-2.5 py-1 text-xs font-medium text-muted-foreground transition-colors data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Manual"
                        }
                    }

                    div {
                        class: "flex items-center gap-2",
                        if let Some(payload) = copy_payload {
                            button {
                                r#type: "button",
                                onclick: move |_| {
                                    copy_to_clipboard(&payload);
                                    copied.set(true);
                                    schedule_copied_reset(copied);
                                },
                                class: "inline-flex h-7 items-center gap-1.5 rounded-md border border-input bg-background px-2.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                if copied() {
                                    Check { class: "h-3.5 w-3.5 text-foreground", "aria-hidden": "true" }
                                    span { "Copied" }
                                } else {
                                    Copy { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                    span { "Copy" }
                                }
                            }
                        } else {
                            span {
                                class: "font-mono text-[11px] text-muted-foreground",
                                "{filename}"
                            }
                        }
                        // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
                        {()}
                    }
                }

                TabsContent {
                    value: "preview".to_string(),
                    class: "outline-hidden",
                    div {
                        class: "flex min-h-[260px] w-full items-center justify-center bg-background p-6 sm:p-10",
                        for _ in std::iter::once(&name) {
                            div {
                                key: "{name}",
                                class: "contents",
                                {render_demo(&name)}
                            }
                        }
                    }
                    if let Some(desc) = description.as_deref().filter(|d| !d.trim().is_empty()) {
                        div {
                            class: "border-t border-border bg-muted/20 px-4 py-2.5 text-xs text-muted-foreground",
                            "{desc}"
                        }
                    }
                }

                TabsContent {
                    value: "code".to_string(),
                    class: "bg-muted/20 outline-hidden",
                    if let Some(html) = demo_html {
                        ScrollAreaRoot {
                            r#type: ScrollAreaType::Hover,
                            class: "w-full",
                            ScrollAreaViewport {
                                class: "max-h-[420px] w-full overscroll-contain focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring",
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
                    } else if let Some(raw) = raw_demo {
                        pre {
                            class: "code-block-scroll max-h-[420px] overflow-auto p-4 font-mono text-[13px] leading-relaxed text-foreground",
                            code { "{raw}" }
                        }
                    } else {
                        div {
                            class: "p-6 text-sm text-muted-foreground",
                            "Demo source for "
                            code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground", "{name}" }
                            " is not available."
                        }
                    }
                }

                TabsContent {
                    value: "cli".to_string(),
                    class: "bg-muted/20 p-5 outline-hidden",
                    div {
                        class: "space-y-3",
                        div {
                            class: "flex items-center gap-2 text-xs font-medium text-muted-foreground",
                            Terminal { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                            span { "Install via shadcn-dioxus CLI" }
                        }
                        pre {
                            class: "overflow-x-auto rounded-md border border-border bg-background p-3.5 font-mono text-[13px] text-foreground",
                            code { "{cli_command}" }
                        }
                    }
                }

                TabsContent {
                    value: "manual".to_string(),
                    class: "bg-muted/20 outline-hidden",
                    if let Some(html) = component_html {
                        div {
                            div {
                                class: "border-b border-border px-4 py-2 font-mono text-xs text-muted-foreground",
                                "src/components/ui/{component_slug}.rs"
                            }
                            ScrollAreaRoot {
                                r#type: ScrollAreaType::Hover,
                                class: "w-full",
                                ScrollAreaViewport {
                                    class: "max-h-[420px] w-full overscroll-contain focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring",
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
                        }
                    } else {
                        div {
                            class: "p-6 text-sm text-muted-foreground",
                            "Manual source for "
                            code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground", "{component_slug}" }
                            " is not bundled yet. Use the CLI tab or check the repository registry."
                        }
                    }
                }
            }
        }
    }
}
