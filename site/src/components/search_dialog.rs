use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_icons::lucide::{FileText, Search, X};
use monoxus::dialog::{
    DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot,
    DialogTitle,
};
use monoxus::foundation::shared::Orientation;
use monoxus::scroll_area::{
    ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaType, ScrollAreaViewport,
};

use crate::docs_data::{SearchEntry, search_index};

fn search_docs(query: &str) -> Vec<&'static SearchEntry> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return search_index().iter().collect();
    }
    let terms: Vec<&str> = q.split_whitespace().collect();
    let mut scored: Vec<(usize, &'static SearchEntry)> = search_index()
        .iter()
        .filter_map(|doc| {
            let title_lc = doc.title.to_ascii_lowercase();
            let desc_lc = doc.description.to_ascii_lowercase();
            let slug_lc = doc.slug.to_ascii_lowercase();
            let sec_lc = doc.section.to_ascii_lowercase();

            let mut score = 0usize;
            for term in &terms {
                let mut matched = false;
                if title_lc.contains(term) {
                    score += if title_lc == *term { 20 } else { 10 };
                    matched = true;
                }
                if slug_lc.contains(term) {
                    score += 6;
                    matched = true;
                }
                if desc_lc.contains(term) {
                    score += 4;
                    matched = true;
                }
                if doc
                    .keywords
                    .iter()
                    .any(|kw| kw.to_ascii_lowercase().contains(term))
                {
                    score += 3;
                    matched = true;
                }
                if sec_lc.contains(term) {
                    score += 2;
                    matched = true;
                }
                if !matched {
                    return None;
                }
            }
            Some((score, doc))
        })
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.cmp(b.1.title)));
    scored.into_iter().map(|(_, doc)| doc).collect()
}

/// Global command/search dialog triggered by `Cmd+K`, `Ctrl+K`, `/`, or header button.
#[component]
pub fn SearchDialog(open: Signal<bool>) -> Element {
    let navigator = use_navigator();
    let mut query = use_signal(String::new);
    let mut active_idx = use_signal(|| 0usize);

    #[cfg(target_arch = "wasm32")]
    {
        use std::{cell::RefCell, rc::Rc};
        use wasm_bindgen::{JsCast, closure::Closure};

        let listener_slot = use_hook(|| {
            Rc::new(RefCell::new(
                None::<Closure<dyn FnMut(web_sys::KeyboardEvent)>>,
            ))
        });

        let register_slot = listener_slot.clone();
        use_effect(move || {
            if register_slot.borrow().is_some() {
                return;
            }
            let mut open_sig = open;
            let cb = Closure::wrap(Box::new(move |evt: web_sys::KeyboardEvent| {
                let key = evt.key();
                let is_cmd_k = (evt.meta_key() || evt.ctrl_key())
                    && !evt.alt_key()
                    && (key == "k" || key == "K");
                let is_slash = key == "/" && !evt.meta_key() && !evt.ctrl_key() && !evt.alt_key();

                if is_cmd_k {
                    evt.prevent_default();
                    let next = !open_sig.try_peek().map(|v| *v).unwrap_or(false);
                    let _ = open_sig.try_write().map(|mut v| *v = next);
                    return;
                }

                if is_slash && !is_editable_active_element() {
                    evt.prevent_default();
                    let _ = open_sig.try_write().map(|mut v| *v = true);
                }
            }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);

            if let Some(window) = web_sys::window() {
                let _ = window.add_event_listener_with_callback(
                    "keydown",
                    cb.as_ref().unchecked_ref(),
                );
            }
            *register_slot.borrow_mut() = Some(cb);
        });

        let cleanup_slot = listener_slot.clone();
        use_drop(move || {
            if let Some(cb) = cleanup_slot.borrow_mut().take() {
                if let Some(window) = web_sys::window() {
                    let _ = window.remove_event_listener_with_callback(
                        "keydown",
                        cb.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    use_effect(move || {
        if !open() {
            query.set(String::new());
            active_idx.set(0);
        }
    });

    let results = search_docs(&query());
    let result_count = results.len();
    let clamped_idx = if result_count == 0 {
        0
    } else {
        active_idx().min(result_count - 1)
    };

    let navigate_to = move |path: &'static str| {
        let mut open_sig = open;
        open_sig.set(false);
        navigator.push(path);
    };

    rsx! {
        DialogRoot {
            open: Some(open()),
            on_open_change: move |next| {
                let mut open_sig = open;
                open_sig.set(next);
            },
            DialogPortal {
                DialogOverlay {
                    class: "fixed inset-0 z-50 bg-black/50 backdrop-blur-[2px] transition-opacity duration-150 ease-out data-[starting-style]:opacity-0 data-[ending-style]:opacity-0",
                }
                DialogContent {
                    class: "fixed left-1/2 top-[12vh] z-50 w-[min(92vw,36rem)] -translate-x-1/2 overflow-hidden rounded-xl border border-border bg-popover text-popover-foreground shadow-lg outline-hidden transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",
                    DialogTitle { class: "sr-only", "Search documentation" }
                    DialogDescription {
                        class: "sr-only",
                        "Search shadcn-dioxus guides, installation docs, registry references, and components."
                    }

                    div {
                        class: "flex items-center gap-3 border-b border-border px-4 py-3",
                        Search {
                            class: "h-4 w-4 shrink-0 text-muted-foreground",
                            "aria-hidden": "true",
                        }
                        input {
                            r#type: "text",
                            autofocus: true,
                            value: "{query}",
                            placeholder: "Search documentation and components...",
                            aria_label: "Search documentation",
                            class: "w-full bg-transparent text-sm text-foreground placeholder:text-muted-foreground focus:outline-hidden",
                            oninput: move |evt| {
                                query.set(evt.value());
                                active_idx.set(0);
                            },
                            onkeydown: move |evt| {
                                match evt.key() {
                                    Key::Named(NamedKey::ArrowDown) => {
                                        evt.prevent_default();
                                        if result_count > 0 {
                                            active_idx.set((clamped_idx + 1) % result_count);
                                        }
                                    }
                                    Key::Named(NamedKey::ArrowUp) => {
                                        evt.prevent_default();
                                        if result_count > 0 {
                                            active_idx.set((clamped_idx + result_count - 1) % result_count);
                                        }
                                    }
                                    Key::Named(NamedKey::Enter) => {
                                        if let Some(entry) = results.get(clamped_idx) {
                                            evt.prevent_default();
                                            let path = entry.path;
                                            let mut open_sig = open;
                                            open_sig.set(false);
                                            navigator.push(path);
                                        }
                                    }
                                    _ => {}
                                }
                            },
                        }
                        DialogClose {
                            class: "inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            span { class: "sr-only", "Close search" }
                            X { class: "h-4 w-4", "aria-hidden": "true" }
                        }
                    }

                    ScrollAreaRoot {
                        r#type: ScrollAreaType::Auto,
                        class: "max-h-[360px] w-full overflow-hidden",
                        ScrollAreaViewport {
                            class: "max-h-[360px] w-full overscroll-contain p-2 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring",
                            if results.is_empty() {
                                div {
                                    class: "py-10 text-center text-sm text-muted-foreground",
                                    "No results found for \"{query}\"."
                                }
                            } else {
                                div {
                                    role: "listbox",
                                    class: "space-y-1",
                                    for (idx, entry) in results.iter().enumerate() {
                                        {
                                            let is_active = idx == clamped_idx;
                                            let row_cls = if is_active {
                                                "flex w-full items-start gap-3 rounded-md bg-accent px-3 py-2.5 text-left transition-colors focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                                            } else {
                                                "flex w-full items-start gap-3 rounded-md px-3 py-2.5 text-left transition-colors hover:bg-accent/60 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                                            };
                                            let target_path = entry.path;
                                            rsx! {
                                                button {
                                                    key: "{entry.path}",
                                                    r#type: "button",
                                                    role: "option",
                                                    aria_selected: "{is_active}",
                                                    class: "{row_cls}",
                                                    onmouseenter: move |_| active_idx.set(idx),
                                                    onclick: move |_| navigate_to(target_path),
                                                    FileText {
                                                        class: "mt-0.5 h-4 w-4 shrink-0 text-muted-foreground",
                                                        "aria-hidden": "true",
                                                    }
                                                    div {
                                                        class: "min-w-0 flex-1",
                                                        div {
                                                            class: "flex items-center justify-between gap-2",
                                                            span {
                                                                class: "truncate text-sm font-medium text-foreground",
                                                                "{entry.title}"
                                                            }
                                                            span {
                                                                class: "shrink-0 rounded-md border border-border bg-background px-1.5 py-0.5 text-[11px] font-medium text-muted-foreground",
                                                                "{entry.section}"
                                                            }
                                                        }
                                                        p {
                                                            class: "mt-0.5 truncate text-xs text-muted-foreground",
                                                            "{entry.description}"
                                                        }
                                                    }
                                                    // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
                                                    {()}
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        ScrollAreaScrollbar {
                            orientation: Orientation::Vertical,
                            class: "flex w-2 touch-none select-none p-0.5 transition-colors",
                            ScrollAreaThumb {
                                class: "relative flex-1 rounded-full bg-border hover:bg-muted-foreground/60",
                            }
                        }
                    }

                    div {
                        class: "flex items-center justify-between border-t border-border bg-muted/30 px-4 py-2 text-[11px] text-muted-foreground",
                        div {
                            class: "flex items-center gap-3",
                            span {
                                kbd { class: "rounded border border-input bg-background px-1 py-0.5 font-mono text-[10px] text-foreground", "↑↓" }
                                " Navigate"
                            }
                            span {
                                kbd { class: "rounded border border-input bg-background px-1 py-0.5 font-mono text-[10px] text-foreground", "↵" }
                                " Open"
                            }
                        }
                        span {
                            kbd { class: "rounded border border-input bg-background px-1 py-0.5 font-mono text-[10px] text-foreground", "Esc" }
                            " Close"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn is_editable_active_element() -> bool {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let Some(el) = document.active_element() else {
        return false;
    };
    let tag = el.tag_name();
    if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
        return true;
    }
    el.dyn_ref::<web_sys::HtmlElement>()
        .is_some_and(|html| html.is_content_editable())
}
