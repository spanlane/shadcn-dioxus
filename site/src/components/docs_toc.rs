use dioxus::prelude::*;
use shadcn_dioxus::cn2;

use crate::docs_data::TocEntry;

#[cfg(target_arch = "wasm32")]
struct ActiveTocObserver {
    observer: web_sys::IntersectionObserver,
    _callback: wasm_bindgen::closure::Closure<
        dyn FnMut(web_sys::js_sys::Array, web_sys::IntersectionObserver),
    >,
}

/// Sticky right-rail table of contents with typed `web-sys` `IntersectionObserver` scroll-spy.
#[component]
pub fn DocsTableOfContents(
    items: Vec<TocEntry>,
    #[props(default, into)] class: Option<String>,
) -> Element {
    #[allow(unused_mut)]
    let mut active_id: Signal<Option<String>> = use_signal(|| None);

    #[cfg(target_arch = "wasm32")]
    {
        let current_ids: Vec<String> = items.iter().map(|item| item.id.to_string()).collect();
        let mut tracked_ids = use_signal(|| current_ids.clone());

        if *tracked_ids.peek() != current_ids {
            tracked_ids.set(current_ids);
            active_id.set(None);
        }

        let mut alive = use_hook(|| CopyValue::new(true));
        let mut observer_slot: CopyValue<Option<ActiveTocObserver>> =
            use_hook(|| CopyValue::new(None));

        use_effect(move || {
            use wasm_bindgen::{JsCast, closure::Closure};

            let ids = tracked_ids();

            if let Ok(mut slot) = observer_slot.try_write()
                && let Some(prev) = slot.take()
            {
                prev.observer.disconnect();
            }

            if ids.is_empty() {
                return;
            }

            let Some(document) = web_sys::window().and_then(|w| w.document()) else {
                return;
            };

            let mut active_sig = active_id;
            let cb = Closure::<dyn FnMut(web_sys::js_sys::Array, web_sys::IntersectionObserver)>::new(
                move |entries: web_sys::js_sys::Array, _| {
                    if !alive.try_read().is_ok_and(|a| *a) {
                        return;
                    }
                    for entry in entries.iter() {
                        if let Ok(entry) = entry.dyn_into::<web_sys::IntersectionObserverEntry>()
                            && entry.is_intersecting()
                        {
                            let id = entry.target().id();
                            if !id.is_empty() {
                                let _ = active_sig.try_write().map(|mut s| *s = Some(id));
                            }
                        }
                    }
                },
            );

            let init = web_sys::IntersectionObserverInit::new();
            init.set_root_margin("0% 0% -80% 0%");

            if let Ok(observer) =
                web_sys::IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init)
            {
                for id in &ids {
                    if let Some(el) = document.get_element_by_id(id) {
                        observer.observe(&el);
                    }
                }
                if let Ok(mut slot) = observer_slot.try_write() {
                    *slot = Some(ActiveTocObserver {
                        observer,
                        _callback: cb,
                    });
                }
            }
        });

        use_drop(move || {
            if let Ok(mut flag) = alive.try_write() {
                *flag = false;
            }
            if let Ok(mut slot) = observer_slot.try_write()
                && let Some(active_obs) = slot.take()
            {
                active_obs.observer.disconnect();
            }
        });
    }

    if items.is_empty() {
        return rsx! {};
    }

    let container_class = cn2("flex flex-col gap-2 p-4 pt-0 text-sm", class.as_deref());
    let active = active_id();

    rsx! {
        div {
            class: "{container_class}",
            p {
                class: "sticky top-0 h-6 bg-background text-xs font-medium text-muted-foreground",
                "On This Page"
            }
            for item in items.iter() {
                {
                    let is_active = active.as_deref() == Some(item.id);
                    let href = format!("#{}", item.id);
                    let depth = item.level.to_string();
                    rsx! {
                        a {
                            key: "{item.id}",
                            href: "{href}",
                            "data-active": if is_active { "true" } else { "false" },
                            "data-depth": "{depth}",
                            class: "text-[0.8rem] text-muted-foreground no-underline transition-colors hover:text-foreground data-[active=true]:font-medium data-[active=true]:text-foreground data-[depth=3]:pl-4 data-[depth=4]:pl-6",
                            "{item.text}"
                        }
                    }
                }
            }
        }
    }
}
