//! Responsive viewport breakpoint hook (`use_is_mobile`).

use dioxus::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use oxidase::WatcherGuard;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

/// Viewport width threshold (in CSS pixels) below which the layout is considered mobile.
pub const MOBILE_BREAKPOINT: f64 = 768.0;

#[must_use]
fn is_mobile_width(width: f64) -> bool {
    width > 0.0 && width < MOBILE_BREAKPOINT
}

fn sync_mobile_signal(mut is_mobile: Signal<bool>, alive: CopyValue<bool>, width: f64) {
    if width > 0.0 && alive.try_read().is_ok_and(|a| *a) {
        let next = is_mobile_width(width);
        if is_mobile.try_read().is_ok_and(|cur| *cur != next) {
            let _ = is_mobile.try_write().map(|mut s| *s = next);
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct MobileMediaListener {
    mql: web_sys::MediaQueryList,
    callback: Closure<dyn FnMut(web_sys::Event)>,
}

/// Returns a reactive signal indicating whether the viewport width is narrower
/// than [`MOBILE_BREAKPOINT`] (`768px`).
///
/// Initializes to `false` for SSR safety, measures the initial viewport width
/// cross-host via `oxidase::window().inner_width().await`, on `wasm32`
/// attaches a live `matchMedia("(max-width: 767px)")` `"change"` listener, and
/// on native hosts attaches an `oxidase` root-element resize observer that
/// tracks window width updates cleanly with `use_drop` teardown.
pub fn use_is_mobile() -> Signal<bool> {
    let is_mobile = use_signal(|| false);
    let mut alive = use_hook(|| CopyValue::new(true));
    #[cfg(target_arch = "wasm32")]
    let mut listener_slot: CopyValue<Option<MobileMediaListener>> =
        use_hook(|| CopyValue::new(None));
    #[cfg(not(target_arch = "wasm32"))]
    let mut resize_guard: CopyValue<Option<WatcherGuard>> = use_hook(|| CopyValue::new(None));

    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            if listener_slot.try_read().is_ok_and(|slot| slot.is_none())
                && let Some(window) = web_sys::window()
                && let Ok(Some(mql)) = window.match_media("(max-width: 767px)")
            {
                let cb = Closure::<dyn FnMut(web_sys::Event)>::new(move |_evt: web_sys::Event| {
                    if let Some(win) = web_sys::window()
                        && let Ok(width_val) = win.inner_width()
                        && let Some(width) = width_val.as_f64()
                    {
                        sync_mobile_signal(is_mobile, alive, width);
                    }
                });
                let _ =
                    mql.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
                listener_slot.set(Some(MobileMediaListener { mql, callback: cb }));
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(doc) = oxidase::dom::Document::current() {
                sync_mobile_signal(is_mobile, alive, doc.inner_size().0);

                if resize_guard.try_read().is_ok_and(|slot| slot.is_none()) {
                    let target_id = if doc.element_by_id("main").is_some() {
                        Some(String::from("main"))
                    } else if let Some(root_el) = doc
                        .query_selector("body")
                        .or_else(|| doc.query_selector("html"))
                    {
                        if let Some(existing) = root_el.id().filter(|id| !id.is_empty()) {
                            Some(existing)
                        } else {
                            let fallback_id = String::from("shadcn-viewport-root");
                            root_el.set_attribute("id", &fallback_id);
                            Some(fallback_id)
                        }
                    } else {
                        None
                    };

                    if let Some(id) = target_id {
                        let runtime = dioxus::core::Runtime::try_current();
                        let scope_id = runtime.as_ref().and_then(|rt| rt.try_current_scope_id());
                        if let Ok(guard) =
                            oxidase::dom::observer::observe_element_resize(&id, move |entry| {
                                let width = oxidase::dom::Document::current()
                                    .map(|d| d.inner_size().0)
                                    .filter(|&w| w > 0.0)
                                    .unwrap_or(entry.content_rect.width);
                                if let Some(rt) = &runtime {
                                    let scope = scope_id.unwrap_or(dioxus::core::ScopeId::ROOT);
                                    rt.in_scope(scope, || {
                                        sync_mobile_signal(is_mobile, alive, width);
                                    });
                                } else {
                                    sync_mobile_signal(is_mobile, alive, width);
                                }
                            })
                        {
                            resize_guard.set(Some(guard));
                        }
                    }
                }
            }
        }

        spawn(async move {
            if let Ok(width) = oxidase::window().inner_width().await {
                sync_mobile_signal(is_mobile, alive, width);
            }
        });
    });

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        #[cfg(target_arch = "wasm32")]
        if let Ok(mut slot) = listener_slot.try_write()
            && let Some(listener) = slot.take()
        {
            let _ = listener.mql.remove_event_listener_with_callback(
                "change",
                listener.callback.as_ref().unchecked_ref(),
            );
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok(mut slot) = resize_guard.try_write()
            && let Some(guard) = slot.take()
        {
            guard.stop();
        }
    });

    is_mobile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_width_threshold_matches_breakpoint() {
        assert!(!is_mobile_width(0.0));
        assert!(!is_mobile_width(-100.0));
        assert!(is_mobile_width(375.0));
        assert!(is_mobile_width(767.0));
        assert!(!is_mobile_width(MOBILE_BREAKPOINT));
        assert!(!is_mobile_width(1280.0));
    }

    #[test]
    fn use_is_mobile_mounts_and_drops_cleanly_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            let mobile = use_is_mobile();
            rsx! {
                div { "data-mobile": "{mobile()}" }
            }
        });
        dom.rebuild_in_place();
    }
}
