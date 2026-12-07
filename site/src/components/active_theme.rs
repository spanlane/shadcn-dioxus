use std::fmt::Write as _;

use dioxus::prelude::*;
use shadcn_dioxus_schema::find_theme;

/// `localStorage` key storing the active `.theme-container` color theme name.
pub const ACTIVE_THEME_STORAGE_KEY: &str = "shadcn-dioxus-active-theme";

/// Shared context holding the active showcase theme signal.
///
/// Stored as `Option<String>` so SSR and initial WASM hydration frame 0 both evaluate
/// identically (`None` -> `"neutral"`) before post-hydration `use_effect` reads `localStorage`.
#[derive(Clone, Copy)]
pub struct ActiveThemeContext(pub Signal<Option<String>>);

impl ActiveThemeContext {
    /// Returns the active theme name, defaulting to `"neutral"` when unset.
    pub fn current(&self) -> String {
        (self.0)()
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "neutral".to_string())
    }

    /// Updates the active theme signal and persists it to `localStorage` on `wasm32`.
    ///
    /// Selecting `"neutral"` (or an empty string) resets the signal to `None` and removes
    /// the stored key from `localStorage`.
    pub fn set(&mut self, theme: String) {
        if theme.is_empty() || theme == "neutral" {
            self.0.set(None);
            persist_active_theme_to_storage(None);
        } else {
            persist_active_theme_to_storage(Some(&theme));
            self.0.set(Some(theme));
        }
    }
}

/// Consumes the active [`ActiveThemeContext`].
pub fn use_active_theme() -> ActiveThemeContext {
    use_context::<ActiveThemeContext>()
}

/// Builds the `.theme-container` and `.dark .theme-container` CSS override rules
/// for `theme_name`.
///
/// Returns an empty string for `"neutral"`, empty names, or unknown themes.
pub fn build_theme_container_css(theme_name: &str) -> String {
    if theme_name.is_empty() || theme_name == "neutral" {
        return String::new();
    }

    let Some(theme) = find_theme(theme_name) else {
        return String::new();
    };

    let mut css = String::new();
    css.push_str(".theme-container {\n");
    for (k, v) in theme.light {
        let key = k.strip_prefix("--").unwrap_or(k);
        let _ = writeln!(css, "  --{key}: {v};");
    }
    css.push_str("}\n.dark .theme-container {\n");
    for (k, v) in theme.dark {
        let key = k.strip_prefix("--").unwrap_or(k);
        let _ = writeln!(css, "  --{key}: {v};");
    }
    css.push('}');
    css
}

/// Declaratively synchronizes `<style id="shadcn-active-theme">` in `document.head`
/// with [`ActiveThemeContext`] via keyed `document::Style`.
#[component]
pub fn ActiveTheme() -> Element {
    let ctx = use_active_theme();
    let css = build_theme_container_css(&ctx.current());

    rsx! {
        if !css.is_empty() {
            document::Style { id: "shadcn-active-theme", "{css}" }
        }
    }
}

fn persist_active_theme_to_storage(theme: Option<&str>) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                match theme {
                    Some(name) => {
                        let _ = storage.set_item(ACTIVE_THEME_STORAGE_KEY, name);
                    }
                    None => {
                        let _ = storage.remove_item(ACTIVE_THEME_STORAGE_KEY);
                    }
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = theme;
    }
}

#[cfg(test)]
mod tests {
    use super::build_theme_container_css;

    #[test]
    fn neutral_and_empty_return_empty_css() {
        assert!(build_theme_container_css("neutral").is_empty());
        assert!(build_theme_container_css("").is_empty());
    }

    #[test]
    fn blue_theme_emits_light_and_dark_theme_container_rules() {
        let css = build_theme_container_css("blue");
        assert!(css.contains(".theme-container {"));
        assert!(css.contains(".dark .theme-container {"));
        assert!(css.contains("--primary:"));
    }

    #[test]
    fn unknown_theme_returns_empty_css() {
        assert!(build_theme_container_css("nonexistent-theme").is_empty());
    }
}
