use dioxus::prelude::*;
use dioxus_icons::lucide::Terminal;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Collapsible, CollapsibleContent, CollapsibleTrigger,
    Separator, SeparatorOrientation, Tabs, TabsContent, TabsList, TabsTrigger, cn,
};

use crate::components::copy_button::CopyButton;
use crate::components::doc_renderer::DocRenderer;
use crate::components::icons::LanguageIcon;
use crate::docs_data::CodeTab;

#[cfg(target_arch = "wasm32")]
const INSTALL_TYPE_STORAGE_KEY: &str = "shadcn-dioxus-install-type";

#[component]
pub fn CodeBlock(
    #[props(into)] lang: String,
    #[props(default)] title: Option<String>,
    #[props(default = false)] show_line_numbers: bool,
    #[props(default = false)] collapsible: bool,
    #[props(default, into)] class: Option<String>,
    #[props(default, into)] figure_class: Option<String>,
    #[props(into)] raw: String,
    #[props(into)] highlighted: String,
) -> Element {
    let trimmed = raw.trim();
    let is_cli_command = matches!(lang.as_str(), "bash" | "sh" | "zsh" | "shell")
        && title.is_none()
        && trimmed.lines().count() == 1
        && (trimmed.starts_with("shadcn-dioxus ")
            || trimmed.starts_with("cargo ")
            || trimmed.starts_with("dx ")
            || trimmed.starts_with("rustup "));

    let merged_figure_class = cn([
        figure_class.as_deref().unwrap_or(""),
        if collapsible {
            ""
        } else {
            class.as_deref().unwrap_or("")
        },
    ]);
    let figure_class_attr = (!merged_figure_class.is_empty()).then_some(merged_figure_class);
    let copy_btn_class = collapsible.then(|| "top-1.5! right-2".to_string());

    let figure = if is_cli_command {
        rsx! {
            figure {
                "data-rehype-pretty-code-figure": "",
                class: figure_class_attr,
                div {
                    class: "flex h-10 items-center gap-2 border-b border-border/50 px-3",
                    div {
                        class: "flex size-4 items-center justify-center rounded-[1px] bg-foreground opacity-70",
                        Terminal { class: "size-3 text-code", "aria-hidden": "true" }
                    }
                    span {
                        class: "font-mono text-xs text-muted-foreground",
                        "Terminal"
                    }
                }
                CopyButton {
                    value: raw,
                    class: "top-1.5! right-2",
                }
                pre {
                    "data-not-typeset": "",
                    "data-language": "{lang}",
                    class: "no-scrollbar min-w-0 overflow-x-auto px-4 py-3.5 outline-none",
                    code {
                        "data-language": "{lang}",
                        class: "relative font-mono text-sm leading-none",
                        dangerous_inner_html: "{highlighted}",
                    }
                }
            }
        }
    } else {
        rsx! {
            figure {
                "data-rehype-pretty-code-figure": "",
                "data-collapsible-code": collapsible.then_some("true"),
                class: figure_class_attr,
                if let Some(title_text) = title {
                    figcaption {
                        "data-not-typeset": "",
                        "data-rehype-pretty-code-title": "",
                        "data-language": "{lang}",
                        class: "flex items-center gap-2 text-code-foreground [&_svg]:size-4 [&_svg]:text-code-foreground [&_svg]:opacity-70",
                        LanguageIcon {
                            lang: lang.clone(),
                            class: "size-4".to_string(),
                        }
                        "{title_text}"
                    }
                }
                CopyButton {
                    value: raw,
                    class: copy_btn_class,
                }
                pre {
                    "data-not-typeset": "",
                    "data-language": "{lang}",
                    class: "no-scrollbar min-w-0 overflow-x-auto overflow-y-auto overscroll-x-contain overscroll-y-auto px-4 py-3.5 outline-none has-data-highlighted-line:px-0 has-data-line-numbers:px-0",
                    code {
                        "data-language": "{lang}",
                        "data-line-numbers": show_line_numbers.then_some(""),
                        dangerous_inner_html: "{highlighted}",
                    }
                }
            }
        }
    };

    if collapsible {
        rsx! {
            CodeCollapsibleWrapper {
                class: class,
                {figure}
            }
        }
    } else {
        figure
    }
}

#[component]
pub fn CodeCollapsibleWrapper(
    #[props(default, into)] class: Option<String>,
    children: Element,
) -> Element {
    let mut is_open = use_signal(|| false);
    let merged_class = cn([
        "group/collapsible relative md:-mx-1",
        class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        Collapsible {
            open: Some(is_open()),
            on_open_change: move |v| is_open.set(v),
            class: merged_class,
            div {
                class: "absolute top-1.5 right-9 z-10 flex items-center",
                CollapsibleTrigger {
                    child: move |attrs| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                class: "h-7 rounded-md px-2 text-muted-foreground",
                                attributes: attrs,
                                {if is_open() { "Collapse" } else { "Expand" }}
                            }
                        }
                    },
                }
                Separator {
                    orientation: SeparatorOrientation::Vertical,
                    class: "mx-1.5 h-4! self-center!",
                }
            }
            CollapsibleContent {
                force_mount: true,
                class: "relative mt-6 overflow-hidden data-[state=closed]:max-h-64 data-[state=closed]:[content-visibility:auto] [&>figure]:mt-0 [&>figure]:md:mx-0!",
                {children}
            }
            CollapsibleTrigger {
                class: "absolute inset-x-0 -bottom-2 flex h-20 items-center justify-center rounded-b-lg bg-gradient-to-b from-code/70 to-code text-sm text-muted-foreground group-data-[state=open]/collapsible:hidden",
                {if is_open() { "Collapse" } else { "Expand" }}
            }
        }
    }
}

#[component]
pub fn CodeTabs(tabs: &'static [CodeTab]) -> Element {
    let default_val = tabs
        .iter()
        .find(|t| t.value == "cli")
        .or_else(|| tabs.first())
        .map(|t| t.value)
        .unwrap_or("cli");
    #[allow(unused_mut)]
    let mut active = use_signal(|| default_val.to_string());

    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    if let Ok(Some(saved)) = storage.get_item(INSTALL_TYPE_STORAGE_KEY) {
                        if tabs.iter().any(|t| t.value == saved) {
                            active.set(saved);
                        }
                    }
                }
            }
        }
    });

    rsx! {
        Tabs {
            class: "relative mt-6 w-full *:data-[slot=tabs-list]:gap-6",
            value: Some(active()),
            on_value_change: move |next: String| {
                active.set(next.clone());
                #[cfg(target_arch = "wasm32")]
                {
                    if let Some(window) = web_sys::window() {
                        if let Ok(Some(storage)) = window.local_storage() {
                            let _ = storage.set_item(INSTALL_TYPE_STORAGE_KEY, &next);
                        }
                    }
                }
            },
            TabsList {
                class: "justify-start gap-4 rounded-none bg-transparent px-0",
                for tab in tabs.iter() {
                    TabsTrigger {
                        key: "{tab.value}",
                        value: tab.value,
                        class: "not-typeset rounded-none border-0 border-b-2 border-transparent bg-transparent px-0 pb-3 text-base text-muted-foreground hover:text-primary data-active:border-primary data-active:bg-transparent data-active:text-foreground data-active:shadow-none! dark:data-active:border-primary dark:data-active:bg-transparent",
                        "{tab.label}"
                    }
                }
            }
            for tab in tabs.iter() {
                TabsContent {
                    key: "{tab.value}",
                    value: tab.value,
                    class: "relative [&_h3.font-heading]:text-base [&_h3.font-heading]:font-medium *:[figure]:first:mt-0 [&>.steps]:mt-6",
                    DocRenderer {
                        blocks: tab.blocks,
                    }
                }
            }
        }
    }
}
