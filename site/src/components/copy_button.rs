use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy};
use monoxus::foundation::compose::merge_props;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Tooltip, TooltipContent, TooltipTrigger, cn};

/// Copies `text` to the browser clipboard on `wasm32`, falling back to a hidden
/// `<textarea>` + `document.execCommand("copy")` when `navigator.clipboard` is
/// unavailable or rejects. No-op on non-wasm targets.
pub fn copy_to_clipboard_with_fallback(text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if text.is_empty() {
            return;
        }
        let Ok(text_json) = serde_json::to_string(text) else {
            return;
        };
        let script = format!(
            r#"(function(t){{
                function fallback(v) {{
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
                if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {{
                    navigator.clipboard.writeText(t).catch(function() {{ fallback(t); }});
                }} else {{
                    fallback(t);
                }}
            }})({text_json});"#
        );
        let _ = dioxus::document::eval(&script);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = text;
    }
}

fn schedule_copied_reset_guarded(
    copied: Signal<bool>,
    generation: Signal<u64>,
    target_generation: u64,
) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};

        if let Some(window) = web_sys::window() {
            let mut copied_sig = copied;
            let gen_sig = generation;
            let cb = Closure::once_into_js(move || {
                if gen_sig.try_read().is_ok_and(|g| *g == target_generation) {
                    let _ = copied_sig.try_write().map(|mut c| *c = false);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                2000,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut copied_sig = copied;
        let gen_sig = generation;
        spawn(async move {
            futures_timer::Delay::new(std::time::Duration::from_millis(2000)).await;
            if gen_sig.try_read().is_ok_and(|g| *g == target_generation) {
                let _ = copied_sig.try_write().map(|mut c| *c = false);
            }
        });
    }
}

#[component]
pub fn CopyButton(
    #[props(into)] value: String,
    #[props(default, into)] class: Option<String>,
    #[props(default = ButtonVariant::Ghost)] variant: ButtonVariant,
) -> Element {
    let mut copied = use_signal(|| false);
    let mut generation = use_signal(|| 0u64);
    let is_copied = copied();

    let button_class = cn([
        "absolute top-3 right-2 z-10 size-7 bg-code hover:opacity-100 focus-visible:opacity-100",
        class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        Tooltip {
            close_on_trigger_click: Some(false),
            TooltipTrigger {
                class: None,
                child: move |attrs| {
                    let value_for_click = value.clone();
                    let merged_attrs = merge_props(
                        attrs,
                        vec![
                            Attribute::new("data-slot", "copy-button", None, false),
                            Attribute::new(
                                "data-copied",
                                if is_copied { "true" } else { "false" },
                                None,
                                false,
                            ),
                        ],
                    );
                    rsx! {
                        Button {
                            variant: variant,
                            size: ButtonSize::Icon,
                            class: button_class.clone(),
                            attributes: merged_attrs,
                            on_click: move |_| {
                                copy_to_clipboard_with_fallback(&value_for_click);
                                copied.set(true);
                                let next_generation = generation.peek().wrapping_add(1);
                                generation.set(next_generation);
                                schedule_copied_reset_guarded(copied, generation, next_generation);
                            },
                            span { class: "sr-only", "Copy" }
                            if is_copied {
                                Check { class: "size-3.5", "aria-hidden": "true" }
                            } else {
                                Copy { class: "size-3.5", "aria-hidden": "true" }
                            }
                        }
                    }
                },
            }
            TooltipContent {
                {if is_copied { "Copied" } else { "Copy to Clipboard" }}
            }
        }
    }
}
