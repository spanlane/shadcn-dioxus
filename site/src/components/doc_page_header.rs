use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowLeft, ArrowRight};
use shadcn_dioxus::{ButtonSize, ButtonVariant, button_variants};

use crate::components::docs_copy_page::DocsCopyPage;

/// Header section for documentation and component pages.
///
/// `prev` and `next` tuples carry `(title, path)`.
#[component]
pub fn DocPageHeader(
    title: String,
    description: String,
    raw_md: String,
    page_path: String,
    prev: Option<(&'static str, &'static str)>,
    next: Option<(&'static str, &'static str)>,
) -> Element {
    let nav_btn_class = button_variants(
        ButtonVariant::Secondary,
        ButtonSize::Icon,
        Some("extend-touch-target size-8 rounded-md border-0 shadow-none md:size-7"),
    );

    rsx! {
        div {
            class: "flex flex-col gap-2",
            div {
                class: "flex flex-col gap-2",
                div {
                    class: "flex items-center justify-between md:items-start",
                    h1 {
                        class: "scroll-m-24 text-3xl font-semibold tracking-tight sm:text-3xl",
                        "{title}"
                    }
                    div {
                        class: "docs-nav flex items-center gap-2",
                        DocsCopyPage {
                            raw_md,
                            page_path,
                        }
                        div {
                            class: "ml-auto flex gap-2",
                            if let Some((prev_title, prev_path)) = prev {
                                Link {
                                    to: prev_path,
                                    "data-slot": "button",
                                    class: "{nav_btn_class}",
                                    title: "{prev_title}",
                                    ArrowLeft { class: "size-4", "aria-hidden": "true" }
                                    span { class: "sr-only", "Previous: {prev_title}" }
                                }
                            }
                            if let Some((next_title, next_path)) = next {
                                Link {
                                    to: next_path,
                                    "data-slot": "button",
                                    class: "{nav_btn_class}",
                                    title: "{next_title}",
                                    span { class: "sr-only", "Next: {next_title}" }
                                    ArrowRight { class: "size-4", "aria-hidden": "true" }
                                }
                            }
                        }
                    }
                }
                if !description.is_empty() {
                    p {
                        class: "text-[1.05rem] text-muted-foreground sm:text-base sm:text-balance md:max-w-[80%]",
                        "{description}"
                    }
                }
            }
        }
    }
}

pub(crate) fn schedule_copied_reset(copied: Signal<bool>) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};

        if let Some(window) = web_sys::window() {
            let mut sig = copied;
            let cb = Closure::once_into_js(move || {
                let _ = sig.try_write().map(|mut s| *s = false);
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1800,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = copied;
    }
}
