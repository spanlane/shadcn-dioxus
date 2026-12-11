use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronDown, Copy};
use monoxus::foundation::overlay::PlacementAlign;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuTrigger, Popover, PopoverAnchor, PopoverContent, PopoverTrigger, Separator,
    SeparatorOrientation,
};

use crate::components::copy_button::copy_to_clipboard_with_fallback;
use crate::components::icons::{ChatGptIcon, ClaudeIcon, MarkdownIcon};
use crate::docs_data::SITE_ORIGIN;

fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3 / 2);
    for byte in input.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            other => {
                const HEX: &[u8; 16] = b"0123456789ABCDEF";
                out.push('%');
                out.push(HEX[(other >> 4) as usize] as char);
                out.push(HEX[(other & 0x0F) as usize] as char);
            }
        }
    }
    out
}

fn schedule_copy_reset(
    copied: Signal<bool>,
    copy_gen: Signal<u64>,
    expected_gen: u64,
    delay_ms: i32,
) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};

        if let Some(window) = web_sys::window() {
            let mut copied_sig = copied;
            let cb = Closure::once_into_js(move || {
                if copy_gen.try_read().is_ok_and(|g| *g == expected_gen) {
                    let _ = copied_sig.try_write().map(|mut s| *s = false);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                delay_ms,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut copied_sig = copied;
        let gen_sig = copy_gen;
        let delay = std::time::Duration::from_millis(delay_ms.max(0) as u64);
        spawn(async move {
            futures_timer::Delay::new(delay).await;
            if gen_sig.try_read().is_ok_and(|g| *g == expected_gen) {
                let _ = copied_sig.try_write().map(|mut s| *s = false);
            }
        });
    }
}

fn copy_markdown_page(md_path: &str, fallback_md: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let Ok(url_json) = serde_json::to_string(md_path) else {
            copy_to_clipboard_with_fallback(fallback_md);
            return;
        };
        let Ok(fallback_json) = serde_json::to_string(fallback_md) else {
            return;
        };
        let script = format!(
            r#"(function(mdUrl, fallback) {{
                function fallbackCopy(v) {{
                    if (!v) return;
                    var ta = document.createElement("textarea");
                    ta.value = v;
                    ta.setAttribute("readonly", "");
                    ta.style.position = "fixed";
                    ta.style.opacity = "0";
                    ta.style.pointerEvents = "none";
                    document.body.appendChild(ta);
                    ta.focus();
                    ta.select();
                    try {{ ta.setSelectionRange(0, v.length); }} catch (_) {{}}
                    try {{ document.execCommand("copy"); }} catch (_) {{}}
                    document.body.removeChild(ta);
                }}
                function writeText(v) {{
                    if (!v) return;
                    if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {{
                        navigator.clipboard.writeText(v).catch(function() {{ fallbackCopy(v); }});
                    }} else {{
                        fallbackCopy(v);
                    }}
                }}
                if (typeof fetch === "function") {{
                    fetch(mdUrl, {{ headers: {{ "Accept": "text/markdown, text/plain" }} }})
                        .then(function(resp) {{
                            var ct = (resp.headers.get("content-type") || "").toLowerCase();
                            if (resp.ok && ct.indexOf("text/html") === -1) {{
                                return resp.text();
                            }}
                            return null;
                        }})
                        .then(function(text) {{
                            writeText(text && text.trim().length > 0 ? text : fallback);
                        }})
                        .catch(function() {{
                            writeText(fallback);
                        }});
                }} else {{
                    writeText(fallback);
                }}
            }})({url_json}, {fallback_json});"#
        );
        let _ = dioxus::document::eval(&script);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = md_path;
        copy_to_clipboard_with_fallback(fallback_md);
    }
}

/// Split button allowing readers to copy raw Markdown or open the doc in Markdown / ChatGPT / Claude.
#[component]
pub fn DocsCopyPage(raw_md: String, page_path: String) -> Element {
    let mut copied = use_signal(|| false);
    let mut copy_gen = use_signal(|| 0u64);
    let mut mobile_open = use_signal(|| false);

    let normalized_path = page_path.trim_end_matches('/');
    let md_path = format!("{normalized_path}.md");
    let full_md_url = format!("{SITE_ORIGIN}{md_path}");

    let prompt = format!(
        "I’m looking at this shadcn-dioxus documentation: {full_md_url}.\nHelp me understand how to use it. Be ready to explain concepts, give examples, or help debug based on it."
    );
    let encoded_prompt = percent_encode_query(&prompt);
    let chatgpt_url = format!("https://chatgpt.com/?hints=search&q={encoded_prompt}");
    let claude_url = format!("https://claude.ai/new?q={encoded_prompt}");

    let md_path_for_copy = md_path.clone();
    let md_path_desktop = md_path.clone();
    let chatgpt_url_desktop = chatgpt_url.clone();
    let claude_url_desktop = claude_url.clone();

    let md_path_mobile = md_path;
    let chatgpt_url_mobile = chatgpt_url;
    let claude_url_mobile = claude_url;

    let raw_md_for_copy = raw_md;
    let on_copy = move |_| {
        copy_markdown_page(&md_path_for_copy, &raw_md_for_copy);
        copied.set(true);
        let next_gen = copy_gen().wrapping_add(1);
        copy_gen.set(next_gen);
        schedule_copy_reset(copied, copy_gen, next_gen, 2000);
    };

    rsx! {
        Popover {
            open: Some(mobile_open()),
            on_open_change: move |v| mobile_open.set(v),
            PopoverAnchor {
                class: "group/buttons relative flex rounded-lg bg-secondary *:[[data-slot=button]]:focus-visible:relative *:[[data-slot=button]]:focus-visible:z-10 *:[[data-slot=dropdown-menu-trigger]]:focus-visible:relative *:[[data-slot=dropdown-menu-trigger]]:focus-visible:z-10 *:[[data-slot=popover-trigger]]:focus-visible:relative *:[[data-slot=popover-trigger]]:focus-visible:z-10",
                Button {
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    class: "h-8 shadow-none md:h-7 md:text-[0.8rem]",
                    on_click: on_copy,
                    if copied() {
                        Check { class: "size-3.5", "aria-hidden": "true" }
                    } else {
                        Copy { class: "size-3.5", "aria-hidden": "true" }
                    }
                    "Copy Page"
                }
                DropdownMenu {
                    DropdownMenuTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Icon,
                                    class: "peer -ml-0.5 hidden size-8 shadow-none sm:flex md:size-7 md:text-[0.8rem]",
                                    attributes: attrs,
                                    ChevronDown { class: "size-3.5", "aria-hidden": "true" }
                                    span { class: "sr-only", "Open copy options" }
                                }
                            }
                        }),
                    }
                    DropdownMenuContent {
                        align: PlacementAlign::End,
                        class: "w-max! animate-none! rounded-lg shadow-none",
                        DropdownMenuItem {
                            text_value: "View as Markdown",
                            class: "whitespace-nowrap",
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let href = md_path_desktop.clone();
                                rsx! {
                                    a {
                                        href: "{href}",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        ..attrs,
                                        MarkdownIcon { class: "size-4" }
                                        "View as Markdown"
                                    }
                                }
                            }),
                        }
                        DropdownMenuItem {
                            text_value: "Open in ChatGPT",
                            class: "whitespace-nowrap",
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let href = chatgpt_url_desktop.clone();
                                rsx! {
                                    a {
                                        href: "{href}",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        ..attrs,
                                        ChatGptIcon { class: "size-4" }
                                        "Open in ChatGPT"
                                    }
                                }
                            }),
                        }
                        DropdownMenuItem {
                            text_value: "Open in Claude",
                            class: "whitespace-nowrap",
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let href = claude_url_desktop.clone();
                                rsx! {
                                    a {
                                        href: "{href}",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        ..attrs,
                                        ClaudeIcon { class: "size-4" }
                                        "Open in Claude"
                                    }
                                }
                            }),
                        }
                    }
                }
                PopoverTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Icon,
                                class: "peer -ml-0.5 flex size-8 shadow-none sm:hidden",
                                attributes: attrs,
                                ChevronDown { class: "size-3.5", "aria-hidden": "true" }
                                span { class: "sr-only", "Open copy options" }
                            }
                        }
                    }),
                }
                Separator {
                    orientation: SeparatorOrientation::Vertical,
                    class: "absolute top-1 right-8 z-0 h-6! bg-foreground/5! peer-focus-visible:opacity-0 sm:right-7 sm:h-5!",
                }
            }
            PopoverContent {
                align: PlacementAlign::Start,
                class: "w-52 origin-center! rounded-lg bg-background/70 p-1 shadow-none backdrop-blur-sm dark:bg-background/60",
                Button {
                    href: md_path_mobile,
                    target: "_blank",
                    rel: "noopener noreferrer",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    class: "w-full justify-start gap-2 text-sm font-normal",
                    on_click: move |_| mobile_open.set(false),
                    MarkdownIcon { class: "size-4 text-muted-foreground" }
                    "View as Markdown"
                }
                Button {
                    href: chatgpt_url_mobile,
                    target: "_blank",
                    rel: "noopener noreferrer",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    class: "w-full justify-start gap-2 text-sm font-normal",
                    on_click: move |_| mobile_open.set(false),
                    ChatGptIcon { class: "size-4 text-muted-foreground" }
                    "Open in ChatGPT"
                }
                Button {
                    href: claude_url_mobile,
                    target: "_blank",
                    rel: "noopener noreferrer",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Lg,
                    class: "w-full justify-start gap-2 text-sm font-normal",
                    on_click: move |_| mobile_open.set(false),
                    ClaudeIcon { class: "size-4 text-muted-foreground" }
                    "Open in Claude"
                }
            }
        }
    }
}
