use dioxus::prelude::*;
use shadcn_dioxus_schema::{PresetConfig, encode_preset};

#[cfg(target_arch = "wasm32")]
use shadcn_dioxus_schema::{STYLES, decode_preset, google_fonts_url, resolve_theme_vars};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};

use crate::theme::use_theme;
#[cfg(target_arch = "wasm32")]
use crate::theme::ThemeMode;

#[cfg(target_arch = "wasm32")]
const PRESET_STORAGE_KEY: &str = "shadcn-dioxus-preset";
#[cfg(target_arch = "wasm32")]
const DYNAMIC_FONT_LINK_ID: &str = "shadcn-dynamic-font";

/// Shared context holding the active V2 design system preset signal.
///
/// Stored as `Option<PresetConfig>` so SSR and initial WASM hydration frame 0 both evaluate
/// identically (`None` -> `PresetConfig::default()`) before post-hydration `use_effect` resolves
/// URL `?preset=` / `?mode=` parameters or `localStorage["shadcn-dioxus-preset"]`.
#[derive(Clone, Copy)]
pub struct DesignSystemContext {
    pub preset: Signal<Option<PresetConfig>>,
}

impl DesignSystemContext {
    /// Returns the currently active [`PresetConfig`], falling back to `PresetConfig::default()`.
    pub fn current(&self) -> PresetConfig {
        (self.preset)().unwrap_or_default()
    }

    /// Replaces the active preset configuration and persists its encoded V2 code to `localStorage`.
    pub fn set(&mut self, config: PresetConfig) {
        persist_preset_to_storage(&config);
        self.preset.set(Some(config));
    }

    /// Mutates a copy of the active preset configuration and applies it via [`Self::set`].
    pub fn update(&mut self, f: impl FnOnce(&mut PresetConfig)) {
        let mut next = self.current();
        f(&mut next);
        self.set(next);
    }

    /// Resets the active preset configuration back to defaults and clears document overrides.
    pub fn reset(&mut self) {
        clear_preset_from_storage();
        clear_design_system_from_dom();
        self.preset.set(None);
    }

    /// Synchronizes `?preset=<code>` in the browser URL via `history.replaceState` without reload.
    pub fn sync_url(&self, config: &PresetConfig) {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                let location = window.location();
                let pathname = location.pathname().unwrap_or_else(|_| "/".to_string());
                let search = location.search().unwrap_or_default();
                let hash = location.hash().unwrap_or_default();

                if let Ok(params) = web_sys::UrlSearchParams::new_with_str(&search) {
                    let code = encode_preset(config);
                    params.set("preset", &code);
                    let query: JsValue = params.to_string().into();
                    let query_str = query.as_string().unwrap_or_default();
                    let next_url = if query_str.is_empty() {
                        format!("{pathname}{hash}")
                    } else {
                        format!("{pathname}?{query_str}{hash}")
                    };
                    if let Ok(history) = window.history() {
                        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&next_url));
                    }
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = config;
        }
    }

    /// Encodes the active preset configuration as a V2 Base62 preset code (e.g. `"b0"`).
    pub fn code(&self) -> String {
        encode_preset(&self.current())
    }
}

/// Consumes the active [`DesignSystemContext`].
pub fn use_design_system() -> DesignSystemContext {
    use_context::<DesignSystemContext>()
}

/// Copies `text` to the browser clipboard when running on `wasm32`; no-op on server.
pub fn copy_text_to_clipboard(text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            let _ = window.navigator().clipboard().write_text(text);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = text;
    }
}

#[cfg(target_arch = "wasm32")]
struct MenuColorObserverHandle {
    observer: web_sys::MutationObserver,
    _callback: wasm_bindgen::closure::Closure<
        dyn FnMut(web_sys::js_sys::Array, web_sys::MutationObserver),
    >,
}

#[cfg(target_arch = "wasm32")]
impl Drop for MenuColorObserverHandle {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Provides reactive V2 preset state synchronized with URL query parameters, `localStorage`,
/// `<html>` `style-*` classes, resolved OKLCH CSS custom properties, dynamic Google Fonts,
/// and `.cn-menu-target` / `cn-menu-translucent` menu color classes.
///
/// Must be mounted inside [`crate::theme::ThemeProvider`].
#[component]
pub fn DesignSystemProvider(children: Element) -> Element {
    #[allow(unused_mut)]
    let mut preset_signal: Signal<Option<PresetConfig>> = use_signal(|| None);
    #[allow(unused_mut, unused_variables)]
    let mut hydrated: Signal<bool> = use_signal(|| false);
    #[allow(unused_mut, unused_variables)]
    let mut theme = use_theme();

    #[cfg(target_arch = "wasm32")]
    let menu_color_observer = use_hook(|| {
        std::rc::Rc::new(std::cell::RefCell::new(None::<MenuColorObserverHandle>))
    });

    #[cfg(target_arch = "wasm32")]
    let effect_observer = menu_color_observer.clone();
    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            // Subscribe to ThemeContext so toggling light/dark re-applies resolved CSS variables.
            let is_dark = theme.is_dark();

            if !hydrated() {
                let (initial_preset, url_mode) = hydrate_initial_state();
                if let Some(mode) = url_mode {
                    theme.set(mode);
                }
                let effective_dark = url_mode.map(ThemeMode::is_dark).unwrap_or(is_dark);
                hydrated.set(true);
                if let Some(cfg) = initial_preset {
                    apply_design_system_to_dom(&cfg, effective_dark);
                    *effect_observer.borrow_mut() = sync_menu_color(&cfg.menu_color);
                    preset_signal.set(Some(cfg));
                } else {
                    *effect_observer.borrow_mut() = sync_menu_color("default");
                }
                return;
            }

            if let Some(cfg) = preset_signal() {
                apply_design_system_to_dom(&cfg, is_dark);
                *effect_observer.borrow_mut() = sync_menu_color(&cfg.menu_color);
            } else {
                *effect_observer.borrow_mut() = sync_menu_color("default");
            }
        }
    });

    #[cfg(target_arch = "wasm32")]
    {
        let cleanup_observer = menu_color_observer.clone();
        use_drop(move || {
            let _ = cleanup_observer.borrow_mut().take();
        });
    }

    use_context_provider(|| DesignSystemContext {
        preset: preset_signal,
    });

    rsx! {
        {children}
    }
}

fn clear_preset_from_storage() {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.remove_item(PRESET_STORAGE_KEY);
            }
        }
    }
}

fn clear_design_system_from_dom() {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        if let Some(root) = document.document_element() {
            let class_list = root.class_list();
            for style_name in STYLES {
                let _ = class_list.remove_1(&format!("style-{style_name}"));
            }
            let _ = class_list.add_1(&format!("style-{}", STYLES[0]));
            if let Some(html_el) = root.dyn_ref::<web_sys::HtmlElement>() {
                let style = html_el.style();
                let resolved = resolve_theme_vars(&PresetConfig::default());
                let _ = style.remove_property("--radius");
                for key in resolved
                    .light
                    .keys()
                    .chain(resolved.dark.keys())
                    .chain(resolved.theme.keys())
                {
                    let prop = if key.starts_with("--") {
                        key.clone()
                    } else {
                        format!("--{key}")
                    };
                    let _ = style.remove_property(&prop);
                }
            }
        }
        if let Some(existing) = document.get_element_by_id(DYNAMIC_FONT_LINK_ID) {
            existing.remove();
        }
        apply_menu_color_to_dom(false, false);
    }
}

fn persist_preset_to_storage(config: &PresetConfig) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let code = encode_preset(config);
                let _ = storage.set_item(PRESET_STORAGE_KEY, &code);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = config;
    }
}

#[cfg(target_arch = "wasm32")]
fn hydrate_initial_state() -> (Option<PresetConfig>, Option<ThemeMode>) {
    let mut url_preset: Option<PresetConfig> = None;
    let mut url_mode: Option<ThemeMode> = None;

    if let Some(window) = web_sys::window() {
        if let Ok(search) = window.location().search() {
            if let Ok(params) = web_sys::UrlSearchParams::new_with_str(&search) {
                if let Some(code) = params.get("preset") {
                    url_preset = decode_preset(&code);
                }
                if let Some(mode) = params.get("mode") {
                    url_mode = match mode.as_str() {
                        "dark" => Some(ThemeMode::Dark),
                        "light" => Some(ThemeMode::Light),
                        _ => None,
                    };
                }
            }
        }

        if let Some(cfg) = url_preset {
            return (Some(cfg), url_mode);
        }

        if let Ok(Some(storage)) = window.local_storage() {
            if let Ok(Some(saved)) = storage.get_item(PRESET_STORAGE_KEY) {
                if let Some(cfg) = decode_preset(&saved) {
                    return (Some(cfg), url_mode);
                }
            }
        }
    }

    (None, url_mode)
}

#[cfg(target_arch = "wasm32")]
fn apply_design_system_to_dom(config: &PresetConfig, is_dark: bool) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };

    if let Some(root) = document.document_element() {
        // 1. Apply active `style-*` class (remove all 8 known styles first).
        let class_list = root.class_list();
        for style_name in STYLES {
            let class_name = format!("style-{style_name}");
            let _ = class_list.remove_1(&class_name);
        }
        let active_style = if STYLES.contains(&config.style.as_str()) {
            config.style.as_str()
        } else {
            STYLES[0]
        };
        let _ = class_list.add_1(&format!("style-{active_style}"));

        // 2. Apply resolved OKLCH light/dark CSS custom properties + font variables.
        if let Some(html_el) = root.dyn_ref::<web_sys::HtmlElement>() {
            let style = html_el.style();
            let resolved = resolve_theme_vars(config);

            // Always apply `--radius` from `resolved.light` so dark mode keeps radius overrides.
            if let Some(radius) = resolved.light.get("radius") {
                let _ = style.set_property("--radius", radius);
            }

            let color_vars = if is_dark {
                &resolved.dark
            } else {
                &resolved.light
            };
            for (key, value) in color_vars {
                let prop = if key.starts_with("--") {
                    key.clone()
                } else {
                    format!("--{key}")
                };
                let _ = style.set_property(&prop, value);
            }

            for (key, value) in &resolved.theme {
                let prop = if key.starts_with("--") {
                    key.clone()
                } else {
                    format!("--{key}")
                };
                let _ = style.set_property(&prop, value);
            }
        }
    }

    // 3. Synchronize dynamic Google Fonts `<link id="shadcn-dynamic-font">`.
    match google_fonts_url(&config.font, &config.font_heading) {
        Some(url) => {
            if let Some(existing) = document.get_element_by_id(DYNAMIC_FONT_LINK_ID) {
                if existing.get_attribute("href").as_deref() != Some(url.as_str()) {
                    let _ = existing.set_attribute("href", &url);
                }
            } else if let Some(head) = document.head() {
                if let Ok(link) = document.create_element("link") {
                    link.set_id(DYNAMIC_FONT_LINK_ID);
                    let _ = link.set_attribute("rel", "stylesheet");
                    let _ = link.set_attribute("href", &url);
                    let _ = head.append_child(&link);
                }
            }
        }
        None => {
            if let Some(existing) = document.get_element_by_id(DYNAMIC_FONT_LINK_ID) {
                existing.remove();
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn apply_menu_color_to_dom(is_inverted: bool, is_translucent: bool) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Ok(all_elements) = document.query_selector_all(".cn-menu-target, [data-menu-translucent]")
    else {
        return;
    };
    let len = all_elements.length();
    if len == 0 {
        return;
    }

    let mut elements = Vec::with_capacity(len as usize);
    for i in 0..len {
        let Some(node) = all_elements.get(i) else {
            continue;
        };
        let Ok(el) = node.dyn_into::<web_sys::Element>() else {
            continue;
        };
        let class_list = el.class_list();
        let needs_dark =
            class_list.contains("cn-menu-target") && class_list.contains("dark") != is_inverted;
        let needs_translucent = if is_translucent {
            !class_list.contains("cn-menu-translucent") || el.has_attribute("data-menu-translucent")
        } else {
            class_list.contains("cn-menu-translucent")
        };
        if needs_dark || needs_translucent {
            elements.push(el);
        }
    }

    if elements.is_empty() {
        return;
    }

    for el in &elements {
        if let Some(html_el) = el.dyn_ref::<web_sys::HtmlElement>() {
            let _ = html_el.style().set_property("transition", "none");
        }
    }

    for el in &elements {
        let class_list = el.class_list();
        if class_list.contains("cn-menu-target") && class_list.contains("dark") != is_inverted {
            if is_inverted {
                let _ = class_list.add_1("dark");
            } else {
                let _ = class_list.remove_1("dark");
            }
        }

        if is_translucent {
            if !class_list.contains("cn-menu-translucent") {
                let _ = class_list.add_1("cn-menu-translucent");
            }
            if el.has_attribute("data-menu-translucent") {
                let _ = el.remove_attribute("data-menu-translucent");
            }
        } else if class_list.contains("cn-menu-translucent") {
            let _ = class_list.remove_1("cn-menu-translucent");
            let _ = el.set_attribute("data-menu-translucent", "");
        }
    }

    if let Some(body) = document.body() {
        let _ = body.offset_height();
    }

    for el in &elements {
        if let Some(html_el) = el.dyn_ref::<web_sys::HtmlElement>() {
            let _ = html_el.style().remove_property("transition");
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn sync_menu_color(menu_color: &str) -> Option<MenuColorObserverHandle> {
    let is_inverted = matches!(menu_color, "inverted" | "inverted-translucent");
    let is_translucent = matches!(menu_color, "default-translucent" | "inverted-translucent");

    apply_menu_color_to_dom(is_inverted, is_translucent);

    let window = web_sys::window()?;
    let document = window.document()?;
    let body = document.body()?;

    let callback = wasm_bindgen::closure::Closure::wrap(Box::new(
        move |_records: web_sys::js_sys::Array, _observer: web_sys::MutationObserver| {
            apply_menu_color_to_dom(is_inverted, is_translucent);
        },
    )
        as Box<dyn FnMut(web_sys::js_sys::Array, web_sys::MutationObserver)>);

    let observer = web_sys::MutationObserver::new(callback.as_ref().unchecked_ref()).ok()?;
    let init = web_sys::MutationObserverInit::new();
    init.set_child_list(true);
    init.set_subtree(true);
    init.set_attributes(true);
    let filter = web_sys::js_sys::Array::of1(&JsValue::from_str("class"));
    init.set_attribute_filter(&filter);

    if observer.observe_with_options(body.as_ref(), &init).is_err() {
        return None;
    }

    Some(MenuColorObserverHandle {
        observer,
        _callback: callback,
    })
}
