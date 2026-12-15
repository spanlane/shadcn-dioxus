use dioxus::prelude::*;
use monoxus::MonoxusConfig;
use monoxus::foundation::overlay::PortalHost;
use shadcn_dioxus_schema::{PresetConfig, encode_preset, resolve_theme_vars};

#[cfg(target_arch = "wasm32")]
use shadcn_dioxus_schema::{decode_preset, google_fonts_url};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;

#[cfg(target_arch = "wasm32")]
use crate::theme::ThemeMode;
use crate::theme::use_theme;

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

/// Conditionally mounts an extra per-style stylesheet when a route renders a `.style-*`
/// scope other than the statically loaded `"nova"` base style.
#[component]
pub fn ExtraStyleSheet(style: String) -> Element {
    let target_style = normalize_style(&style);

    #[cfg(not(feature = "native"))]
    {
        if target_style == "nova" {
            return rsx! {};
        }

        rsx! {
            for style_name in std::iter::once(target_style) {
                document::Stylesheet {
                    key: "extra-style-{style_name}",
                    id: "shadcn-extra-style-{style_name}",
                    href: style_asset(style_name),
                }
            }
        }
    }

    #[cfg(feature = "native")]
    {
        if matches!(target_style, "nova" | "luma" | "rhea") {
            return rsx! {};
        }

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

/// Builds an inline CSS custom property declaration string (`--radius:...; --key:...;`)
/// from the resolved theme variables for `config` in either light or dark mode.
pub fn preset_inline_style(config: &PresetConfig, is_dark: bool) -> String {
    let resolved = resolve_theme_vars(config);
    let mut out = String::new();

    if let Some(radius) = resolved.light.get("radius") {
        out.push_str("--radius: ");
        out.push_str(radius);
        out.push_str("; ");
    }

    let color_vars = if is_dark {
        &resolved.dark
    } else {
        &resolved.light
    };
    for (key, value) in color_vars {
        if !key.starts_with("--") {
            out.push_str("--");
        }
        out.push_str(key);
        out.push_str(": ");
        out.push_str(value);
        out.push_str("; ");
    }

    for (key, value) in &resolved.theme {
        if !key.starts_with("--") {
            out.push_str("--");
        }
        out.push_str(key);
        out.push_str(": ");
        out.push_str(value);
        out.push_str("; ");
    }

    out
}

/// Scopes dynamic design-system preset styling (`.style-*`, `menu-*`, resolved inline CSS vars,
/// dynamic Google Fonts, and a matching scoped portal host) strictly to preset preview/studio
/// routes (`/create`, `/typeset`, `/preview/:name`) without mutating `<html>`.
#[component]
pub fn PresetScope(
    portal_id: &'static str,
    #[props(default, into)] class: Option<String>,
    children: Element,
) -> Element {
    let ds = use_design_system();
    let theme = use_theme();

    let cfg = ds.current();
    let active_style = normalize_style(&cfg.style);
    let menu_classes = menu_color_classes(&cfg.menu_color);
    let inline_style = preset_inline_style(&cfg, theme.is_dark());

    let mut merged_class = format!("style-{active_style}");
    if !menu_classes.is_empty() {
        merged_class.push(' ');
        merged_class.push_str(menu_classes);
    }
    merged_class.push_str(" bg-background text-foreground font-sans");
    if let Some(extra) = class.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        merged_class.push(' ');
        merged_class.push_str(extra);
    }

    #[cfg(target_arch = "wasm32")]
    {
        use_effect(move || {
            let current_cfg = ds.current();
            sync_dynamic_font_link(&current_cfg);
        });
        use_drop(move || {
            remove_dynamic_font_link();
        });
    }

    rsx! {
        ExtraStyleSheet { style: active_style.to_string() }
        div {
            class: "{merged_class}",
            style: "{inline_style}",
            MonoxusConfig {
                default_portal_to: Some(PortalHost::named(portal_id)),
                {children}
            }
            div {
                id: "{portal_id}",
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

/// Provides reactive V2 preset state synchronized with URL query parameters and `localStorage`,
/// and statically mounts the base `"nova"` stylesheet on Web/SSR.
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
            if !hydrated() {
                let (initial_preset, url_mode) = hydrate_initial_state();
                if let Some(mode) = url_mode {
                    theme.set(mode);
                }
                hydrated.set(true);
                if let Some(cfg) = initial_preset {
                    preset_signal.set(Some(cfg));
                }
            }
        }
    });

    use_context_provider(|| DesignSystemContext {
        preset: preset_signal,
    });

    #[cfg(not(feature = "native"))]
    {
        rsx! {
            document::Stylesheet {
                id: "shadcn-base-style-nova",
                href: style_asset("nova"),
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
    remove_dynamic_font_link();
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
fn remove_dynamic_font_link() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    if let Some(existing) = document.get_element_by_id(DYNAMIC_FONT_LINK_ID) {
        existing.remove();
    }
}

#[cfg(target_arch = "wasm32")]
fn sync_dynamic_font_link(config: &PresetConfig) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };

    // Synchronize dynamic Google Fonts `<link id="shadcn-dynamic-font">`, skipping
    // self-hosted `geist` and `geist-mono` families bundled under `/assets/fonts/`.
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
