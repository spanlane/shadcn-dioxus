use dioxus::prelude::*;
use shadcn_dioxus_schema::{PresetConfig, encode_preset};

#[cfg(target_arch = "wasm32")]
use shadcn_dioxus_schema::{STYLES, decode_preset, google_fonts_url, resolve_theme_vars};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};

#[cfg(target_arch = "wasm32")]
use crate::theme::{ThemeMode, use_theme};

#[cfg(target_arch = "wasm32")]
const PRESET_STORAGE_KEY: &str = "shadcn-dioxus-preset";
#[cfg(target_arch = "wasm32")]
const DYNAMIC_FONT_LINK_ID: &str = "shadcn-dynamic-font";

/// Normalizes a design-system style name to one of the 8 known styles, falling back to `"nova"`.
pub const fn normalize_style(style: &str) -> &'static str {
    match style.as_bytes() {
        b"vega" => "vega",
        b"maia" => "maia",
        b"lyra" => "lyra",
        b"mira" => "mira",
        b"luma" => "luma",
        b"sera" => "sera",
        b"rhea" => "rhea",
        _ => "nova",
    }
}

/// Maps a preset `menu_color` value to root CSS scope classes (`menu-translucent` / `menu-inverted`).
pub const fn menu_color_classes(menu_color: &str) -> &'static str {
    match menu_color.as_bytes() {
        b"default-translucent" => "menu-translucent",
        b"inverted" => "menu-inverted",
        b"inverted-translucent" => "menu-inverted menu-translucent",
        _ => "",
    }
}

/// Resolves the compile-time hashed per-style stylesheet [`Asset`] on Web/SSR targets.
#[cfg(not(feature = "native"))]
pub fn style_asset(style: &str) -> Asset {
    match style {
        "vega" => asset!("/assets/styles/style-vega.css"),
        "maia" => asset!("/assets/styles/style-maia.css"),
        "lyra" => asset!("/assets/styles/style-lyra.css"),
        "mira" => asset!("/assets/styles/style-mira.css"),
        "luma" => asset!("/assets/styles/style-luma.css"),
        "sera" => asset!("/assets/styles/style-sera.css"),
        "rhea" => asset!("/assets/styles/style-rhea.css"),
        _ => asset!("/assets/styles/style-nova.css"),
    }
}

/// Resolves the embedded per-style CSS string on Native targets.
#[cfg(feature = "native")]
pub const fn style_css_str(style: &str) -> &'static str {
    match style.as_bytes() {
        b"vega" => include_str!("../assets/styles/style-vega.css"),
        b"maia" => include_str!("../assets/styles/style-maia.css"),
        b"lyra" => include_str!("../assets/styles/style-lyra.css"),
        b"mira" => include_str!("../assets/styles/style-mira.css"),
        b"luma" => include_str!("../assets/styles/style-luma.css"),
        b"sera" => include_str!("../assets/styles/style-sera.css"),
        b"rhea" => include_str!("../assets/styles/style-rhea.css"),
        _ => include_str!("../assets/styles/style-nova.css"),
    }
}

/// Conditionally mounts an extra per-style stylesheet when a route renders a fixed `.style-*`
/// scope that differs from the currently active design-system style.
#[component]
pub fn ExtraStyleSheet(style: String) -> Element {
    let ds = use_design_system();
    let active_style = normalize_style(&ds.current().style);
    let target_style = normalize_style(&style);

    if active_style == target_style {
        return rsx! {};
    }

    #[cfg(not(feature = "native"))]
    {
        let id = format!("shadcn-extra-style-{target_style}");
        rsx! {
            document::Stylesheet {
                id: "{id}",
                href: style_asset(target_style),
            }
        }
    }

    #[cfg(feature = "native")]
    {
        rsx! {
            for style_name in std::iter::once(target_style) {
                style {
                    key: "extra-style-{style_name}",
                    {style_css_str(style_name)}
                }
            }
        }
    }
}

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

/// Provides reactive V2 preset state synchronized with URL query parameters, `localStorage`,
/// `<html>` `style-*` / `menu-translucent` / `menu-inverted` root classes, resolved OKLCH CSS
/// custom properties, dynamic Google Fonts, and the active per-style stylesheet.
///
/// Must be mounted inside [`crate::theme::ThemeProvider`].
#[component]
pub fn DesignSystemProvider(children: Element) -> Element {
    #[allow(unused_mut)]
    let mut preset_signal: Signal<Option<PresetConfig>> = use_signal(|| None);
    #[cfg(target_arch = "wasm32")]
    let mut hydrated: Signal<bool> = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    let mut theme = use_theme();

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
                    apply_menu_color_classes_to_dom(&cfg.menu_color);
                    preset_signal.set(Some(cfg));
                } else {
                    apply_menu_color_classes_to_dom("default");
                }
                return;
            }

            if let Some(cfg) = preset_signal() {
                apply_design_system_to_dom(&cfg, is_dark);
                apply_menu_color_classes_to_dom(&cfg.menu_color);
            } else {
                apply_menu_color_classes_to_dom("default");
            }
        }
    });

    use_context_provider(|| DesignSystemContext {
        preset: preset_signal,
    });

    #[cfg(not(feature = "native"))]
    {
        let active_style = preset_signal()
            .as_ref()
            .map(|cfg| normalize_style(&cfg.style))
            .unwrap_or("nova");
        rsx! {
            document::Stylesheet {
                id: "shadcn-active-style",
                href: style_asset(active_style),
            }
            {children}
        }
    }

    #[cfg(feature = "native")]
    {
        rsx! {
            {children}
        }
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
        apply_menu_color_classes_to_dom("default");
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

    // 3. Synchronize dynamic Google Fonts `<link id="shadcn-dynamic-font">`, skipping
    //    self-hosted `geist` and `geist-mono` families bundled under `/assets/fonts/`.
    let remote_body = if matches!(config.font.as_str(), "geist" | "geist-mono") {
        ""
    } else {
        config.font.as_str()
    };
    let remote_heading = if config.font_heading == "inherit"
        || matches!(config.font_heading.as_str(), "geist" | "geist-mono")
    {
        "inherit"
    } else {
        config.font_heading.as_str()
    };
    match google_fonts_url(remote_body, remote_heading) {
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
fn apply_menu_color_classes_to_dom(menu_color: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(root) = document.document_element() else {
        return;
    };
    let class_list = root.class_list();
    let is_inverted = matches!(menu_color, "inverted" | "inverted-translucent");
    let is_translucent = matches!(menu_color, "default-translucent" | "inverted-translucent");
    if is_inverted {
        let _ = class_list.add_1("menu-inverted");
    } else {
        let _ = class_list.remove_1("menu-inverted");
    }
    if is_translucent {
        let _ = class_list.add_1("menu-translucent");
    } else {
        let _ = class_list.remove_1("menu-translucent");
    }
}

#[cfg(test)]
mod tests {
    use super::{menu_color_classes, normalize_style};

    #[test]
    fn normalize_style_handles_all_known_styles_and_fallback() {
        for style in ["nova", "vega", "maia", "lyra", "mira", "luma", "sera", "rhea"] {
            assert_eq!(normalize_style(style), style);
        }
        assert_eq!(normalize_style("unknown"), "nova");
        assert_eq!(normalize_style(""), "nova");
    }

    #[test]
    fn menu_color_classes_maps_all_presets() {
        assert_eq!(menu_color_classes("default"), "");
        assert_eq!(menu_color_classes("default-translucent"), "menu-translucent");
        assert_eq!(menu_color_classes("inverted"), "menu-inverted");
        assert_eq!(
            menu_color_classes("inverted-translucent"),
            "menu-inverted menu-translucent"
        );
        assert_eq!(menu_color_classes("other"), "");
    }
}
