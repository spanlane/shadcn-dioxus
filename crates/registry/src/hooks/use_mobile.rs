//! Responsive viewport breakpoint hook (`use_is_mobile`).

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

/// Viewport width threshold (in CSS pixels) below which the layout is considered mobile.
pub const MOBILE_BREAKPOINT: f64 = 768.0;

#[must_use]
fn is_mobile_width(width: f64) -> bool {
    width > 0.0 && width < MOBILE_BREAKPOINT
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
/// cross-host via `oxidase::window().inner_width().await`, and on `wasm32`
/// attaches a live `matchMedia("(max-width: 767px)")` `"change"` listener that
/// is removed on drop without leaking closures.
pub fn use_is_mobile() -> Signal<bool> {
    let mut is_mobile = use_signal(|| false);
    let mut alive = use_hook(|| CopyValue::new(true));
    #[cfg(target_arch = "wasm32")]
    let mut listener_slot: CopyValue<Option<MobileMediaListener>> =
        use_hook(|| CopyValue::new(None));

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
                        && alive.try_read().is_ok_and(|a| *a)
                    {
                        let next = is_mobile_width(width);
                        if is_mobile.try_read().is_ok_and(|cur| *cur != next) {
                            let _ = is_mobile.try_write().map(|mut s| *s = next);
                        }
                    }
                });
                let _ =
                    mql.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
                listener_slot.set(Some(MobileMediaListener { mql, callback: cb }));
            }
        }

        spawn(async move {
            if let Ok(width) = oxidase::window().inner_width().await
                && alive.try_read().is_ok_and(|a| *a)
            {
                let next = is_mobile_width(width);
                if is_mobile.try_read().is_ok_and(|cur| *cur != next) {
                    let _ = is_mobile.try_write().map(|mut s| *s = next);
                }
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
}
