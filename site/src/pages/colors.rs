use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy};

use crate::components::PageHead;
use crate::design_system::copy_text_to_clipboard;
use crate::palette::{COLOR_PALETTES, ColorFormat, contrast_foreground};

#[cfg(target_arch = "wasm32")]
const COLOR_FORMAT_STORAGE_KEY: &str = "shadcn-dioxus-color-format";

#[cfg(target_arch = "wasm32")]
fn load_saved_color_format() -> Option<ColorFormat> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    let raw = storage.get_item(COLOR_FORMAT_STORAGE_KEY).ok()??;
    ColorFormat::from_str(&raw)
}

#[cfg(not(target_arch = "wasm32"))]
fn load_saved_color_format() -> Option<ColorFormat> {
    None
}

#[cfg(target_arch = "wasm32")]
fn save_color_format(format: ColorFormat) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(COLOR_FORMAT_STORAGE_KEY, format.as_str());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_color_format(_format: ColorFormat) {}

/// Tailwind v4 color palette browser at `/colors`.
#[component]
pub fn Colors() -> Element {
    let mut format = use_signal(|| ColorFormat::Oklch);
    let mut copied_key = use_signal(|| Option::<String>::None);
    let mut copy_seq = use_signal(|| 0u64);

    // Hydrate persisted copy format strictly after frame 0 for SSR/hydration parity.
    use_effect(move || {
        if let Some(saved) = load_saved_color_format() {
            if *format.peek() != saved {
                format.set(saved);
            }
        }
    });

    let active_format = format();
    let current_copied = copied_key();

    rsx! {
        PageHead {
            title: "Colors — shadcn-dioxus".to_string(),
            description: "Tailwind v4 OKLCH, HEX, RGB, HSL, and CSS variable color palettes.".to_string(),
            canonical_path: Some("/colors".to_string()),
        }
        div {
            class: "container-wrapper py-8",
            div {
                class: "container",
                div {
                    class: "min-w-0 space-y-8",

            // Page header
            header {
                class: "space-y-2 border-b border-border pb-6",
                h1 {
                    class: "text-3xl font-semibold tracking-tight text-foreground sm:text-4xl",
                    "Tailwind Colors"
                }
                p {
                    class: "max-w-2xl text-sm leading-6 text-muted-foreground sm:text-base",
                    "The complete Tailwind CSS v4 color palette in OKLCH, HEX, RGB, HSL, CSS variables, and utility classes. Click any swatch to copy."
                }
            }

            // Sticky format selector + palette quick-jump bar
            div {
                class: "sticky top-(--header-height) z-30 -mx-2 space-y-3 border-b border-border bg-background/95 px-2 py-3 backdrop-blur-md",
                "data-color-format": "{active_format.as_str()}",
                div {
                    class: "flex flex-wrap items-center justify-between gap-3",
                    div {
                        class: "flex flex-wrap items-center gap-1.5",
                        role: "group",
                        aria_label: "Color copy format",
                        span {
                            class: "mr-1 text-xs font-medium text-muted-foreground",
                            "Format:"
                        }
                        for fmt in ColorFormat::ALL.iter().copied() {
                            {
                                let is_selected = fmt == active_format;
                                let btn_class = if is_selected {
                                    "inline-flex h-8 items-center rounded-md border border-primary bg-primary px-3 text-xs font-medium text-primary-foreground shadow-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background"
                                } else {
                                    "inline-flex h-8 items-center rounded-md border border-input bg-card px-3 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background"
                                };
                                rsx! {
                                    button {
                                        key: "{fmt.as_str()}",
                                        r#type: "button",
                                        class: "{btn_class}",
                                        "aria-pressed": "{is_selected}",
                                        "data-format": "{fmt.as_str()}",
                                        onclick: move |_| {
                                            format.set(fmt);
                                            save_color_format(fmt);
                                        },
                                        "{fmt.label()}"
                                    }
                                }
                            }
                        }
                    }
                    span {
                        class: "text-xs text-muted-foreground",
                        "{COLOR_PALETTES.len()} palettes · 286 swatches"
                    }
                }

                // Quick-jump anchor pills
                nav {
                    aria_label: "Color palettes",
                    class: "flex items-center gap-1.5 overflow-x-auto pb-1",
                    for palette in COLOR_PALETTES.iter() {
                        {
                            let dot_hex = palette
                                .swatches
                                .iter()
                                .find(|s| s.scale == 500)
                                .or_else(|| palette.swatches.first())
                                .map(|s| s.hex)
                                .unwrap_or("#737373");
                            let href = format!("#{}", palette.name);
                            rsx! {
                                a {
                                    key: "{palette.name}",
                                    href: "{href}",
                                    class: "inline-flex shrink-0 items-center gap-1.5 rounded-full border border-border bg-card px-2.5 py-1 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                    span {
                                        class: "h-2.5 w-2.5 rounded-full border border-black/15 dark:border-white/15",
                                        style: "background-color: {dot_hex};",
                                        "aria-hidden": "true",
                                    }
                                    span { "{palette.label}" }
                                }
                            }
                        }
                    }
                }
            }

            // Palette sections
            div {
                class: "space-y-10",
                for palette in COLOR_PALETTES.iter() {
                    section {
                        key: "{palette.name}",
                        id: "{palette.name}",
                        class: "scroll-mt-44 space-y-3",
                        div {
                            class: "flex items-baseline justify-between gap-2",
                            div {
                                class: "flex items-baseline gap-2.5",
                                h2 {
                                    class: "text-lg font-semibold tracking-tight text-foreground",
                                    "{palette.label}"
                                }
                                span {
                                    class: "font-mono text-xs text-muted-foreground",
                                    "{palette.name}"
                                }
                            }
                            span {
                                class: "text-xs text-muted-foreground",
                                "{palette.swatches.len()} shades"
                            }
                        }

                        div {
                            class: "grid grid-cols-2 gap-2.5 sm:grid-cols-4 md:grid-cols-6 lg:grid-cols-11",
                            for swatch in palette.swatches.iter() {
                                {
                                    let fg = contrast_foreground(swatch.hex);
                                    let formatted = active_format.format_value(palette.name, swatch);
                                    let swatch_id = format!("{}-{}", palette.name, swatch.scale);
                                    let is_copied = current_copied.as_deref() == Some(swatch_id.as_str());
                                    let copy_val = formatted.clone();
                                    let copied_id = swatch_id.clone();

                                    rsx! {
                                        button {
                                            key: "{swatch_id}",
                                            r#type: "button",
                                            class: "group relative flex h-28 flex-col justify-between rounded-lg border border-black/10 p-2.5 text-left transition-transform hover:-translate-y-0.5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background dark:border-white/10",
                                            style: "background-color: {swatch.hex}; color: {fg};",
                                            title: "Copy {formatted}",
                                            "data-palette": "{palette.name}",
                                            "data-scale": "{swatch.scale}",
                                            "data-copy-value": "{formatted}",
                                            onclick: move |_| {
                                                copy_text_to_clipboard(&copy_val);
                                                let next_seq = copy_seq().wrapping_add(1);
                                                copy_seq.set(next_seq);
                                                copied_key.set(Some(copied_id.clone()));
                                                schedule_copied_key_reset(copied_key, copy_seq, next_seq);
                                            },
                                            div {
                                                class: "flex items-center justify-between gap-1",
                                                span {
                                                    class: "text-xs font-semibold tabular-nums",
                                                    "{swatch.scale}"
                                                }
                                                if is_copied {
                                                    span {
                                                        class: "inline-flex items-center gap-0.5 rounded bg-black/25 px-1.5 py-0.5 text-[10px] font-semibold text-white backdrop-blur-xs",
                                                        Check { class: "h-2.5 w-2.5", "aria-hidden": "true" }
                                                        "Copied"
                                                    }
                                                } else {
                                                    Copy {
                                                        class: "h-3 w-3 opacity-0 transition-opacity group-hover:opacity-80 group-focus-visible:opacity-80",
                                                        "aria-hidden": "true",
                                                    }
                                                }
                                            }
                                            div {
                                                class: "space-y-0.5",
                                                div {
                                                    class: "truncate font-mono text-[10px] leading-tight opacity-85",
                                                    "{formatted}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
            {()}
                }
            }
        }
    }
}

fn schedule_copied_key_reset(
    copied_key: Signal<Option<String>>,
    copy_seq: Signal<u64>,
    expected_seq: u64,
) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};

        if let Some(window) = web_sys::window() {
            let mut key_sig = copied_key;
            let seq_sig = copy_seq;
            let cb = Closure::once_into_js(move || {
                if seq_sig.try_read().is_ok_and(|s| *s == expected_seq) {
                    let _ = key_sig.try_write().map(|mut k| *k = None);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1800,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (copied_key, copy_seq, expected_seq);
    }
}
