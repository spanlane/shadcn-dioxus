#![allow(dead_code)]

use oxidase::WatcherGuard;

pub(crate) use ui_sdk::foundation::shared::ElementScrollMetrics;

/// Bounding client rectangle measured in viewport coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ElementRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl ElementRect {
    #[inline]
    pub(crate) const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[inline]
    pub(crate) const fn top(&self) -> f64 {
        self.y
    }

    #[inline]
    pub(crate) const fn bottom(&self) -> f64 {
        self.y + self.height
    }

    #[inline]
    pub(crate) const fn left(&self) -> f64 {
        self.x
    }

    #[inline]
    pub(crate) const fn right(&self) -> f64 {
        self.x + self.width
    }
}

/// Measures an element's viewport bounding rectangle via `oxidase`.
pub(crate) fn get_element_client_rect(id: &str) -> Option<ElementRect> {
    let doc = oxidase::dom::Document::current()?;
    let rect = doc.measure_rect(id)?;
    Some(ElementRect::new(rect.x, rect.y, rect.width, rect.height))
}

/// Reads synchronous scroll offsets, scroll dimensions, and client dimensions for `id`.
pub(crate) fn get_element_scroll_metrics(id: &str) -> Option<ElementScrollMetrics> {
    let doc = oxidase::dom::Document::current()?;
    let el = doc.element_by_id(id)?;
    let scroll_left = el.scroll_x_sync().ok()?;
    let scroll_top = el.scroll_y_sync().ok()?;
    let scroll_width = el.scroll_width_sync().ok()?;
    let scroll_height = el.scroll_height_sync().ok()?;
    let client_width = el.client_width_sync().ok()?;
    let client_height = el.client_height_sync().ok()?;
    Some(ElementScrollMetrics {
        scroll_left,
        scroll_top,
        scroll_width,
        scroll_height,
        client_width,
        client_height,
    })
}

/// Scrolls the element identified by `id` vertically to `top`.
///
/// On `wasm32`, honors `smooth` via `ScrollToOptions` (`Smooth` vs `Instant`).
/// On non-`wasm32` hosts, applies synchronous `scroll_to_sync(0.0, top)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn scroll_element_to(id: &str, top: f64, smooth: bool) {
    if let Some(win) = web_sys::window()
        && let Some(doc) = win.document()
        && let Some(el) = doc.get_element_by_id(id)
    {
        let options = web_sys::ScrollToOptions::new();
        options.set_top(top);
        options.set_behavior(if smooth {
            web_sys::ScrollBehavior::Smooth
        } else {
            web_sys::ScrollBehavior::Instant
        });
        el.scroll_to_with_scroll_to_options(&options);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn scroll_element_to(id: &str, top: f64, _smooth: bool) {
    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(id)
    {
        let _ = el.scroll_to_sync(0.0, top);
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native"))]
fn parse_css_px(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("normal") {
        return None;
    }
    let numeric = trimmed.strip_suffix("px").unwrap_or(trimmed).trim();
    numeric.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Measures `(padding_start, padding_end, row_gap)` in pixels for `content_id`.
///
/// On `wasm32`, reads computed `padding-block-start`/`padding-top`,
/// `padding-block-end`/`padding-bottom`, and `row-gap`/`gap`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn measure_content_block_padding_and_gap(content_id: &str) -> (f64, f64, f64) {
    let Some(win) = web_sys::window() else {
        return (0.0, 0.0, 0.0);
    };
    let Some(doc) = win.document() else {
        return (0.0, 0.0, 0.0);
    };
    let Some(el) = doc.get_element_by_id(content_id) else {
        return (0.0, 0.0, 0.0);
    };
    let Ok(Some(style)) = win.get_computed_style(&el) else {
        return (0.0, 0.0, 0.0);
    };

    let read_prop = |primary: &str, fallback: &str| -> f64 {
        style
            .get_property_value(primary)
            .ok()
            .and_then(|v| parse_css_px(&v))
            .or_else(|| {
                style
                    .get_property_value(fallback)
                    .ok()
                    .and_then(|v| parse_css_px(&v))
            })
            .unwrap_or(0.0)
            .max(0.0)
    };

    let padding_start = read_prop("padding-block-start", "padding-top");
    let padding_end = read_prop("padding-block-end", "padding-bottom");
    let row_gap = read_prop("row-gap", "gap");
    (padding_start, padding_end, row_gap)
}

/// Measures `(padding_start, padding_end, row_gap)` in pixels for `content_id` on Blitz Native
/// using `BorderBox` vs `ContentBox` insets and computed `row-gap` where available.
#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
pub(crate) fn measure_content_block_padding_and_gap(content_id: &str) -> (f64, f64, f64) {
    let Some(doc) = oxidase::dom::Document::current() else {
        return (0.0, 0.0, 0.0);
    };
    let Some(border) =
        doc.measure_rect_with_box(content_id, oxidase::dom::ResizeObserverBox::BorderBox)
    else {
        return (0.0, 0.0, 0.0);
    };
    let Some(content) =
        doc.measure_rect_with_box(content_id, oxidase::dom::ResizeObserverBox::ContentBox)
    else {
        return (0.0, 0.0, 0.0);
    };

    let padding_start = (content.y - border.y).max(0.0);
    let padding_end = ((border.y + border.height) - (content.y + content.height)).max(0.0);
    let base_rc = doc.base();
    let row_gap = base_rc
        .try_borrow()
        .ok()
        .and_then(|base| {
            let node_id = base.get_element_by_id(content_id)?;
            let raw = base.resolved_style_value(node_id, "row-gap");
            parse_css_px(&raw).or_else(|| {
                let fallback = base.resolved_style_value(node_id, "gap");
                fallback.split_whitespace().next().and_then(parse_css_px)
            })
        })
        .unwrap_or(0.0)
        .max(0.0);
    (padding_start, padding_end, row_gap)
}

/// Fallback measurement on non-`wasm32`, non-`native` hosts without a live layout engine.
#[cfg(all(not(target_arch = "wasm32"), not(feature = "native")))]
pub(crate) fn measure_content_block_padding_and_gap(_content_id: &str) -> (f64, f64, f64) {
    (0.0, 0.0, 0.0)
}

/// Returns indices into `dom_ids` ordered by true DOM descendant traversal order under `container_id`.
pub(crate) fn query_descendant_order(container_id: &str, dom_ids: &[&str]) -> Vec<usize> {
    if dom_ids.is_empty() {
        return Vec::new();
    }
    let Some(doc) = oxidase::dom::Document::current() else {
        return Vec::new();
    };
    let Ok(ordered_ids) = doc.query_descendant_order(container_id, dom_ids) else {
        return Vec::new();
    };

    let mut indices = Vec::with_capacity(ordered_ids.len());
    for ordered_id in ordered_ids {
        if let Some(idx) = dom_ids.iter().position(|candidate| *candidate == ordered_id)
            && !indices.contains(&idx)
        {
            indices.push(idx);
        }
    }
    indices
}

/// Synchronously blurs the element identified by `id` if present.
pub(crate) fn blur_element_by_id(id: &str) {
    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(id)
    {
        let _ = el.blur_sync();
    }
}

/// Focuses the element identified by `id` synchronously when connected, falling back to a
/// bounded 5-frame deferred retry via `next_frame()` if the element is not yet mounted.
pub(crate) fn focus_element_by_id(id: &str) {
    if id.is_empty() {
        return;
    }
    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(id)
        && el.focus_sync().is_ok()
        && el.has_focus()
    {
        return;
    }

    let target_id = id.to_owned();
    dioxus::core::spawn_forever(async move {
        for _ in 0..5 {
            next_frame().await;
            let Some(doc) = oxidase::dom::Document::current() else {
                continue;
            };
            if let Some(el) = doc.element_by_id(&target_id)
                && el.focus_sync().is_ok()
                && el.has_focus()
            {
                break;
            }
        }
    });
}

/// Starts a scroll monitor on `id`, invoking `cb` inside the captured Dioxus runtime scope.
pub(crate) fn start_element_scroll_monitor(
    id: &str,
    mut cb: impl FnMut() + 'static,
) -> WatcherGuard {
    let runtime = dioxus::core::Runtime::try_current();
    let scope_id = runtime.as_ref().and_then(|rt| rt.try_current_scope_id());
    oxidase::dom::observer::observe_element_scroll(id, move || {
        if let Some(rt) = &runtime {
            let scope = scope_id.unwrap_or(dioxus::core::ScopeId::ROOT);
            rt.in_scope(scope, &mut cb);
        } else {
            cb();
        }
    })
    .unwrap_or_else(|_| WatcherGuard::noop())
}

/// Starts a border-box resize monitor on `id`, invoking `cb` inside the captured Dioxus runtime scope.
pub(crate) fn start_resize_monitor(id: &str, mut cb: impl FnMut() + 'static) -> WatcherGuard {
    let runtime = dioxus::core::Runtime::try_current();
    let scope_id = runtime.as_ref().and_then(|rt| rt.try_current_scope_id());
    oxidase::dom::observer::observe_element_resize(id, move |_entry| {
        if let Some(rt) = &runtime {
            let scope = scope_id.unwrap_or(dioxus::core::ScopeId::ROOT);
            rt.in_scope(scope, &mut cb);
        } else {
            cb();
        }
    })
    .unwrap_or_else(|_| WatcherGuard::noop())
}

/// Awaits the next animation/layout frame via `oxidase`.
pub(crate) async fn next_frame() {
    let _ = oxidase::frame::next_frame().await;
}

/// Invokes native HTML5 constraint validation (`reportValidity()`) on a `<form>` or `<input>`
/// element by ID on `wasm32`. Returns `true` when valid or when not applicable.
#[cfg(target_arch = "wasm32")]
pub(crate) fn report_element_validity(id: &str) -> bool {
    use wasm_bindgen::JsCast;

    let Some(win) = web_sys::window() else {
        return true;
    };
    let Some(doc) = win.document() else {
        return true;
    };
    let Some(el) = doc.get_element_by_id(id) else {
        return true;
    };
    if let Some(form) = el.dyn_ref::<web_sys::HtmlFormElement>() {
        return form.report_validity();
    }
    if let Some(input) = el.dyn_ref::<web_sys::HtmlInputElement>() {
        return input.report_validity();
    }
    true
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn report_element_validity(_id: &str) -> bool {
    true
}
