use serde_json::{Value, json};

pub use shadcn_core::themes::*;

use crate::registry::{RegistryItem, RegistryItemCssVars, RegistryItemType};

/// Wire-schema conversion helpers for [`ThemeDef`].
pub trait ThemeDefExt {
    /// Converts this theme into a schema-compliant `RegistryItem` (`registry:theme`).
    fn to_registry_item(&self) -> RegistryItem;

    /// Emits the JSON payload for `colors/<baseColor>.json`.
    fn to_base_color_json(&self) -> Value;
}

impl ThemeDefExt for ThemeDef {
    fn to_registry_item(&self) -> RegistryItem {
        let mut item = RegistryItem::new(self.name, RegistryItemType::RegistryTheme);
        item.schema = Some("https://shadcn-dioxus.com/schema/registry-item.json".to_string());
        item.title = Some(self.title.to_string());
        item.css_vars = Some(RegistryItemCssVars {
            theme: None,
            light: Some(ThemeDef::entries_to_map(self.light)),
            dark: Some(ThemeDef::entries_to_map(self.dark)),
        });
        item
    }

    fn to_base_color_json(&self) -> Value {
        json!({
            "name": self.name,
            "label": self.title,
            "cssVars": {
                "light": ThemeDef::entries_to_map(self.light),
                "dark": ThemeDef::entries_to_map(self.dark),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preset::{FONTS, PresetConfig, STYLES};

    #[test]
    fn catalog_has_seven_base_colors_and_twenty_four_themes() {
        assert_eq!(base_color_names().len(), 7);
        assert_eq!(all_themes().len(), 24);
        assert_eq!(THEME_DEFS.len(), 24);

        for &base_name in base_color_names() {
            let def = find_theme(base_name).expect("base color definition must exist");
            assert_eq!(def.name, base_name);
            assert!(
                def.light
                    .iter()
                    .any(|&(k, v)| k == "background" && v.starts_with("oklch("))
            );
            assert!(
                def.dark
                    .iter()
                    .any(|&(k, v)| k == "background" && v.starts_with("oklch("))
            );
            assert!(def.light.iter().any(|&(k, v)| k == "radius" && v == "0.625rem"));
        }

        for theme in all_themes() {
            assert_eq!(find_theme(theme.name), Some(theme));
            assert!(
                theme
                    .light
                    .iter()
                    .any(|&(k, v)| k == "primary" && v.starts_with("oklch("))
            );
            assert!(
                theme
                    .dark
                    .iter()
                    .any(|&(k, v)| k == "primary" && v.starts_with("oklch("))
            );
        }

        assert!(find_theme("nonexistent").is_none());
    }

    #[test]
    fn style_metadata_covers_all_eight_preset_styles() {
        assert_eq!(STYLE_METADATA.len(), 8);
        assert_eq!(STYLE_METADATA.len(), STYLES.len());
        for &style in STYLES {
            let meta = STYLE_METADATA
                .iter()
                .find(|m| m.name == style)
                .expect("every preset style must have StyleMetadata");
            assert!(!meta.label.is_empty());
            assert!(!meta.description.is_empty());
        }
    }

    #[test]
    fn resolve_theme_vars_gray_falls_back_to_neutral() {
        let gray_cfg = PresetConfig {
            base_color: "gray".to_string(),
            theme: "gray".to_string(),
            chart_color: Some("gray".to_string()),
            ..PresetConfig::default()
        };
        let neutral_cfg = PresetConfig {
            base_color: "neutral".to_string(),
            theme: "neutral".to_string(),
            chart_color: Some("neutral".to_string()),
            ..PresetConfig::default()
        };
        assert_eq!(
            resolve_theme_vars(&gray_cfg),
            resolve_theme_vars(&neutral_cfg)
        );
    }

    #[test]
    fn resolve_theme_vars_overlays_accent_theme_and_chart_color() {
        let cfg = PresetConfig {
            base_color: "stone".to_string(),
            theme: "blue".to_string(),
            chart_color: Some("emerald".to_string()),
            ..PresetConfig::default()
        };
        let resolved = resolve_theme_vars(&cfg);

        assert_eq!(
            resolved.light.get("foreground").map(String::as_str),
            Some("oklch(0.147 0.004 49.25)")
        );
        assert_eq!(
            resolved.light.get("primary").map(String::as_str),
            Some("oklch(0.488 0.243 264.376)")
        );
        assert_eq!(
            resolved.dark.get("primary").map(String::as_str),
            Some("oklch(0.424 0.199 265.638)")
        );
        assert_eq!(
            resolved.light.get("chart-1").map(String::as_str),
            Some("oklch(0.845 0.143 164.978)")
        );
        assert_eq!(
            resolved.dark.get("chart-5").map(String::as_str),
            Some("oklch(0.432 0.095 166.913)")
        );
    }

    #[test]
    fn resolve_theme_vars_v1_chart_color_fallback() {
        let cfg = PresetConfig {
            base_color: "stone".to_string(),
            theme: "stone".to_string(),
            chart_color: None,
            ..PresetConfig::default()
        };
        let resolved = resolve_theme_vars(&cfg);
        assert_eq!(
            resolved.light.get("chart-1").map(String::as_str),
            Some("oklch(0.897 0.196 126.665)")
        );
        assert_eq!(
            resolved.dark.get("chart-5").map(String::as_str),
            Some("oklch(0.453 0.124 130.933)")
        );
    }

    #[test]
    fn resolve_theme_vars_bold_menu_accent() {
        let cfg = PresetConfig {
            base_color: "zinc".to_string(),
            theme: "violet".to_string(),
            menu_accent: "bold".to_string(),
            ..PresetConfig::default()
        };
        let resolved = resolve_theme_vars(&cfg);

        assert_eq!(resolved.light.get("accent"), resolved.light.get("primary"));
        assert_eq!(
            resolved.light.get("accent-foreground"),
            resolved.light.get("primary-foreground")
        );
        assert_eq!(resolved.dark.get("accent"), resolved.dark.get("primary"));
        assert_eq!(
            resolved.dark.get("accent-foreground"),
            resolved.dark.get("primary-foreground")
        );
        assert_eq!(
            resolved.light.get("accent").map(String::as_str),
            Some("oklch(0.491 0.27 292.581)")
        );
    }

    #[test]
    fn resolve_theme_vars_radii_mapping() {
        assert_eq!(radius_css_value("default"), None);
        assert_eq!(radius_css_value("none"), Some("0"));
        assert_eq!(radius_css_value("small"), Some("0.45rem"));
        assert_eq!(radius_css_value("medium"), Some("0.625rem"));
        assert_eq!(radius_css_value("large"), Some("0.875rem"));

        for (radius_key, expected) in [
            ("default", "0.625rem"),
            ("none", "0"),
            ("small", "0.45rem"),
            ("medium", "0.625rem"),
            ("large", "0.875rem"),
        ] {
            let cfg = PresetConfig {
                radius: radius_key.to_string(),
                ..PresetConfig::default()
            };
            let resolved = resolve_theme_vars(&cfg);
            assert_eq!(
                resolved.light.get("radius").map(String::as_str),
                Some(expected),
                "radius mismatch for {radius_key}"
            );
        }
    }

    #[test]
    fn fonts_and_google_fonts_url_cover_all_preset_fonts() {
        for &font in FONTS {
            let family = font_css_family(font);
            assert!(!family.is_empty(), "empty family for {font}");
            let url = google_fonts_url(font, "inherit")
                .expect("every preset font must have a Google Fonts URL");
            assert!(url.starts_with("https://fonts.googleapis.com/css2?family="));
            assert!(url.ends_with("&display=swap"));
        }

        let default_resolved = resolve_theme_vars(&PresetConfig::default());
        assert_eq!(
            default_resolved.theme.get("--font-sans").map(String::as_str),
            Some("'Inter', ui-sans-serif, system-ui, sans-serif")
        );
        assert_eq!(
            default_resolved
                .theme
                .get("--font-heading")
                .map(String::as_str),
            Some("var(--font-sans)")
        );

        let custom_font_cfg = PresetConfig {
            font: "inter".to_string(),
            font_heading: "playfair-display".to_string(),
            ..PresetConfig::default()
        };
        let resolved = resolve_theme_vars(&custom_font_cfg);
        assert_eq!(
            resolved.theme.get("--font-heading").map(String::as_str),
            Some("'Playfair Display', ui-serif, Georgia, serif")
        );
        assert_eq!(
            google_fonts_url("inter", "playfair-display").as_deref(),
            Some(
                "https://fonts.googleapis.com/css2?family=Inter:wght@100..900&family=Playfair+Display:wght@400..900&display=swap"
            )
        );

        assert_eq!(
            google_fonts_url("geist", "geist").as_deref(),
            Some("https://fonts.googleapis.com/css2?family=Geist:wght@100..900&display=swap")
        );

        assert_eq!(google_fonts_url("unknown-font", "inherit"), None);
    }
}
