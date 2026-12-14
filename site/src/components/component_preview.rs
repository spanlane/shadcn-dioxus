use dioxus::prelude::*;
use dioxus_icons::lucide::CircleAlert;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Direction, DirectionProvider, Popover, PopoverAlign,
    PopoverContent, PopoverSide, PopoverTrigger, Separator, cn,
};

use crate::components::code_block::CodeBlock;
use crate::components::language_selector::{
    Language, LanguageProvider, LanguageSelector, use_language_context,
};
use crate::demos::{demo_source, render_demo};
#[cfg(not(feature = "native"))]
use crate::design_system::{DesignSystemContext, normalize_style};
use crate::docs_data::highlighted_demo;

const BASE_PREVIEW_CLASS: &str = "preview relative flex min-h-72 w-full justify-center p-10 data-[align=center]:items-center data-[align=end]:items-start data-[align=start]:items-start data-[chromeless=true]:h-auto data-[chromeless=true]:p-0 sm:data-[align=end]:items-end";
const COLLAPSED_CODE_PREVIEW_LINES: usize = 3;

fn truncate_highlighted_lines(html: &str, max_lines: usize) -> String {
    let trimmed = html.strip_suffix('\n').unwrap_or(html);
    let mut out = String::new();
    for line in trimmed.split('\n').take(max_lines) {
        if !line.is_empty() {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn preview_code_html(raw: &str, demo_html: Option<&str>, max_lines: usize) -> String {
    match demo_html {
        Some(html) => truncate_highlighted_lines(html, max_lines),
        None => {
            let trimmed = raw.strip_suffix('\n').unwrap_or(raw);
            let mut prefix = String::new();
            for (idx, line) in trimmed.split('\n').take(max_lines).enumerate() {
                if idx > 0 {
                    prefix.push('\n');
                }
                prefix.push_str(line);
            }
            escape_and_wrap_lines(&prefix)
        }
    }
}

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

#[component]
fn RtlPreviewSection(
    name: String,
    align: String,
    chrome_less_on_mobile: bool,
    preview_class: Option<String>,
) -> Element {
    let mut lang_ctx = use_language_context();
    let current_lang = lang_ctx.map(|c| c.get()).unwrap_or(Language::Ar);
    let active_dir = current_lang.dir();
    let active_dir_str = current_lang.dir_str();
    let data_lang = if active_dir == Direction::Rtl {
        Some(current_lang.code())
    } else {
        None
    };
    let merged_preview_class = cn([BASE_PREVIEW_CLASS, preview_class.as_deref().unwrap_or("")]);

    rsx! {
        div {
            class: "flex h-16 items-center border-b px-4",
            LanguageSelector {
                value: current_lang,
                on_value_change: move |next| {
                    if let Some(ref mut ctx) = lang_ctx {
                        ctx.set(next);
                    }
                },
            }
            Popover {
                PopoverTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                class: "ms-auto size-7",
                                attributes: attrs,
                                CircleAlert { class: "size-4", "aria-hidden": "true" }
                                span { class: "sr-only", "Translation notice" }
                            }
                        }
                    }),
                }
                PopoverContent {
                    side: Some(PopoverSide::Bottom),
                    align: PopoverAlign::End,
                    class: "w-56 space-y-2 text-xs",
                    div {
                        "Translations are provided for demonstration purposes and may not be exact."
                    }
                    Separator { class: "-mx-2.5 w-auto!" }
                    div {
                        dir: "rtl",
                        "data-lang": "ar",
                        "تم توفير الترجمة لأغراض العرض التوضيحي فقط وقد لا تكون دقيقة تماماً."
                    }
                    Separator { class: "-mx-2.5 w-auto!" }
                    div {
                        dir: "rtl",
                        "data-lang": "he",
                        "התרגום מסופק למטרות הדגמה בלבד וייתכן שאינו מדויק לחלוטין."
                    }
                }
            }
        }
        div {
            "data-slot": "preview",
            dir: "{active_dir_str}",
            "data-lang": data_lang,
            div {
                "data-align": "{align}",
                "data-chromeless": "{chrome_less_on_mobile}",
                class: "{merged_preview_class}",
                DirectionProvider {
                    dir: Some(active_dir),
                    for _ in std::iter::once(&name) {
                        div {
                            key: "{name}-{current_lang.code()}",
                            class: "contents",
                            {render_demo(&name)}
                        }
                    }
                }
            }
        }
    }
}

/// Interactive component showcase with stacked preview pane, optional RTL switcher,
/// iframe block preview mode, and inline `View Code` reveal.
#[component]
pub fn ComponentPreview(
    name: String,
    #[props(default)] description: String,
    #[props(default = "center".to_string())] align: String,
    #[props(default)] hide_code: bool,
    #[props(default)] chrome_less_on_mobile: bool,
    #[props(default)] caption: Option<String>,
    #[props(default)] preview_class: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(default = "ltr".to_string())] direction: String,
    #[props(default = "example".to_string())] preview_type: String,
) -> Element {
    let mut last_name = use_signal(|| name.clone());
    let mut code_visible = use_signal(|| false);
    #[cfg(not(feature = "native"))]
    let mut iframe_loaded = use_signal(|| false);
    #[cfg(not(feature = "native"))]
    let mut last_iframe_src = use_signal(String::new);

    if *last_name.peek() != name {
        last_name.set(name.clone());
        code_visible.set(false);
    }

    let _ = &description;
    let caption_text = caption.filter(|c| !c.trim().is_empty());

    if preview_type == "block" {
        let block_class = cn([
            "relative mt-6 aspect-[4/2.5] w-full overflow-hidden rounded-2xl border md:-mx-1",
            class.as_deref().unwrap_or(""),
        ]);

        #[cfg(not(feature = "native"))]
        let content = {
            let active_style = try_consume_context::<DesignSystemContext>()
                .map(|ds| normalize_style(&ds.current().style))
                .unwrap_or("nova");
            let iframe_src = format!("/view/{active_style}/{name}");
            if *last_iframe_src.peek() != iframe_src {
                last_iframe_src.set(iframe_src.clone());
                iframe_loaded.set(false);
            }
            let iframe_class = if iframe_loaded() {
                "size-full border-0 transition-opacity duration-150 opacity-100"
            } else {
                "size-full border-0 transition-opacity duration-150 opacity-0"
            };
            let src_for_mount = iframe_src.clone();
            rsx! {
                div {
                    "data-slot": "component-preview",
                    "data-not-typeset": "",
                    "data-lens-component": "{name}",
                    "data-lens-source": "site/src/demos/{name}",
                    class: "{block_class}",
                    div {
                        class: "absolute inset-0 w-[1600px] bg-background",
                        iframe {
                            src: "{iframe_src}",
                            title: "{name}",
                            class: "{iframe_class}",
                            onload: move |_| iframe_loaded.set(true),
                            onmounted: move |_| {
                                #[cfg(target_arch = "wasm32")]
                                {
                                    let target = src_for_mount.clone();
                                    spawn(async move {
                                        let script = format!(
                                            r#"
                                            (() => new Promise((resolve) => {{
                                                const ifr = document.querySelector('iframe[src={src}]');
                                                if (!ifr) {{ resolve(true); return; }}
                                                try {{
                                                    const doc = ifr.contentDocument;
                                                    if (doc && doc.readyState === 'complete' && doc.location && doc.location.href !== 'about:blank') {{
                                                        resolve(true);
                                                        return;
                                                    }}
                                                }} catch (_) {{}}
                                                let done = false;
                                                const finish = () => {{ if (!done) {{ done = true; resolve(true); }} }};
                                                ifr.addEventListener('load', finish, {{ once: true }});
                                                setTimeout(finish, 1500);
                                            }}))()
                                            "#,
                                            src = serde_json::to_string(&target).unwrap_or_else(|_| "\"\"".to_string()),
                                        );
                                        let _ = dioxus::document::eval(&script).await;
                                        if *last_iframe_src.peek() == target {
                                            iframe_loaded.set(true);
                                        }
                                    });
                                }
                                #[cfg(not(target_arch = "wasm32"))]
                                let _ = &src_for_mount;
                            },
                        }
                    }
                }
            }
        };

        #[cfg(feature = "native")]
        let content = {
            let block_content = crate::pages::view::render_block(&name).unwrap_or_else(|| {
                rsx! {
                    div {
                        class: "flex size-full items-center justify-center p-6 text-sm text-muted-foreground",
                        "Block preview `{name}` is unavailable."
                    }
                }
            });
            rsx! {
                div {
                    "data-slot": "component-preview",
                    "data-not-typeset": "",
                    "data-lens-component": "{name}",
                    "data-lens-source": "site/src/demos/{name}",
                    class: "{block_class}",
                    div {
                        class: "absolute inset-0 w-[1600px] overflow-hidden bg-background [&_[data-slot=sidebar-wrapper]]:min-h-full [&_[data-slot=sidebar-wrapper]]:h-full [&_[data-slot=sidebar-container]]:h-full",
                        style: "contain: layout paint; transform: translate(0px, 0px);",
                        {block_content}
                    }
                }
            }
        };

        return if let Some(cap) = caption_text {
            rsx! {
                figure {
                    class: "flex flex-col gap-4",
                    {content}
                    figcaption {
                        class: "text-center text-sm text-muted-foreground",
                        "{cap}"
                    }
                }
            }
        } else {
            content
        };
    }

    let is_rtl = direction == "rtl";
    let is_code_visible = code_visible();
    let raw_demo = demo_source(&name);
    let demo_html = highlighted_demo(&name);
    let outer_class = cn([
        "group relative mt-4 mb-12 flex flex-col overflow-hidden rounded-2xl border",
        class.as_deref().unwrap_or(""),
    ]);
    let merged_preview_class = cn([BASE_PREVIEW_CLASS, preview_class.as_deref().unwrap_or("")]);

    let card = rsx! {
        div {
            "data-slot": "component-preview",
            "data-not-typeset": "",
            "data-lens-component": "{name}",
            "data-lens-source": "site/src/demos/{name}",
            class: "{outer_class}",
            if is_rtl {
                LanguageProvider {
                    default_language: Language::Ar,
                    RtlPreviewSection {
                        name: name.clone(),
                        align: align.clone(),
                        chrome_less_on_mobile,
                        preview_class: preview_class.clone(),
                    }
                }
            } else {
                DirectionProvider {
                    dir: Some(Direction::Ltr),
                    div {
                        "data-slot": "preview",
                        dir: "ltr",
                        div {
                            "data-align": "{align}",
                            "data-chromeless": "{chrome_less_on_mobile}",
                            class: "{merged_preview_class}",
                            for _ in std::iter::once(&name) {
                                div {
                                    key: "{name}",
                                    class: "contents",
                                    {render_demo(&name)}
                                }
                            }
                        }
                    }
                }
            }
            if !hide_code {
                if let Some(raw) = raw_demo {
                    div {
                        "data-slot": "code",
                        "data-code-visible": if is_code_visible { "true" } else { "false" },
                        class: "relative overflow-hidden **:data-[slot=copy-button]:right-4 **:data-[slot=copy-button]:hidden data-[code-visible=true]:**:data-[slot=copy-button]:flex [&_[data-rehype-pretty-code-figure]]:m-0! [&_[data-rehype-pretty-code-figure]]:rounded-t-none [&_[data-rehype-pretty-code-figure]]:border-t [&_[data-rehype-pretty-code-figure]]:border-t-border data-[code-visible=false]:[&_[data-rehype-pretty-code-figure]]:max-h-28 data-[code-visible=false]:[&_[data-rehype-pretty-code-figure]]:overflow-hidden [&_pre]:max-h-72",
                        if is_code_visible && is_rtl {
                            div {
                                class: "relative z-10 no-scrollbar overflow-x-auto border-t border-border bg-code p-6 font-mono text-sm text-muted-foreground",
                                pre {
                                    class: "m-0 whitespace-pre",
                                    "// This preview sets dir and DirectionProvider explicitly.\n// In an RTL app, configure them once at your root layout."
                                }
                                span {
                                    "// See the "
                                    Link {
                                        to: "/docs/rtl",
                                        class: "underline underline-offset-4",
                                        "RTL guide"
                                    }
                                    " for more information."
                                }
                            }
                        }
                        if is_code_visible {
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
                        } else {
                            figure {
                                "data-rehype-pretty-code-figure": "",
                                pre {
                                    "data-not-typeset": "",
                                    "data-language": "rust",
                                    class: "no-scrollbar min-w-0 overflow-hidden px-4 py-3.5 outline-none",
                                    code {
                                        "data-language": "rust",
                                        dangerous_inner_html: "{preview_code_html(raw, demo_html, COLLAPSED_CODE_PREVIEW_LINES)}",
                                    }
                                }
                            }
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
    };

    if let Some(cap) = caption_text {
        let hide_str = if hide_code { "true" } else { "false" };
        let figcaption_class = if hide_code {
            "mt-0 text-center text-sm text-muted-foreground"
        } else {
            "-mt-8 text-center text-sm text-muted-foreground"
        };
        rsx! {
            figure {
                "data-hide-code": "{hide_str}",
                class: "flex flex-col data-[hide-code=true]:gap-4",
                {card}
                figcaption {
                    "data-hide-code": "{hide_str}",
                    class: "{figcaption_class}",
                    "{cap}"
                }
            }
        }
    } else {
        card
    }
}

#[cfg(test)]
mod tests {
    use super::{preview_code_html, truncate_highlighted_lines};

    #[test]
    fn truncate_highlighted_lines_limits_to_max_lines() {
        let html = "<span data-line=\"\">l1</span>\n<span data-line=\"\">l2</span>\n<span data-line=\"\">l3</span>\n<span data-line=\"\">l4</span>\n";
        let truncated = truncate_highlighted_lines(html, 3);
        assert_eq!(
            truncated,
            "<span data-line=\"\">l1</span>\n<span data-line=\"\">l2</span>\n<span data-line=\"\">l3</span>\n"
        );
    }

    #[test]
    fn preview_code_html_falls_back_to_escaped_raw_prefix() {
        let raw = "let a = 1 < 2;\nlet b = 2;\nlet c = 3;\nlet d = 4;\n";
        let preview = preview_code_html(raw, None, 3);
        assert_eq!(preview.lines().count(), 3);
        assert!(preview.contains("1 &lt; 2"));
        assert!(!preview.contains("let d"));
    }
}
