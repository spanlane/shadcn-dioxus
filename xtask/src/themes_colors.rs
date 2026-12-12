use serde_json::{Value, json};
pub use shadcn_dioxus_schema::themes::{BASE_COLOR_NAMES, THEMES, ThemeDef, ThemeDefExt, all_themes};

/// Returns all 7 canonical base color definitions.
pub fn base_colors() -> Vec<&'static ThemeDef> {
    THEMES
        .iter()
        .filter(|t| BASE_COLOR_NAMES.contains(&t.name))
        .collect()
}

/// Emits the JSON payload for `colors/index.json`.
pub fn colors_index_json() -> Value {
    let entries: Vec<Value> = base_colors()
        .into_iter()
        .map(|c| {
            json!({
                "name": c.name,
                "label": c.title,
            })
        })
        .collect();
    Value::Array(entries)
}

/// Emits the JSON payload for `colors/<baseColor>.json`.
pub fn base_color_json(name: &str) -> Option<Value> {
    base_colors()
        .into_iter()
        .find(|c| c.name == name)
        .map(ThemeDefExt::to_base_color_json)
}

/// Emits the JSON payload for `themes/<name>.json` as a serialized `RegistryItem`.
pub fn theme_json(name: &str) -> Option<Value> {
    shadcn_dioxus_schema::themes::find_theme(name).map(|t| {
        serde_json::to_value(t.to_registry_item()).expect("RegistryItem serialization is infallible")
    })
}

#[cfg(test)]
mod tests {
    use shadcn_dioxus_schema::{RegistryItem, RegistryItemType};

    use super::*;

    #[test]
    fn has_seven_base_colors_and_twenty_four_themes_with_oklch_maps() {
        let bases = base_colors();
        assert_eq!(bases.len(), 7);
        assert_eq!(all_themes().len(), 24);

        for base in &bases {
            let payload = base_color_json(base.name).expect("base color json");
            assert_eq!(payload["name"], base.name);
            let light = payload["cssVars"]["light"].as_object().expect("light map");
            let dark = payload["cssVars"]["dark"].as_object().expect("dark map");
            assert!(!light.is_empty());
            assert!(!dark.is_empty());
            assert!(
                light
                    .get("background")
                    .and_then(Value::as_str)
                    .is_some_and(|v| v.starts_with("oklch("))
            );
            assert!(
                dark.get("background")
                    .and_then(Value::as_str)
                    .is_some_and(|v| v.starts_with("oklch("))
            );
        }

        for theme in all_themes() {
            let item_val = theme_json(theme.name).expect("theme json");
            let item: RegistryItem =
                serde_json::from_value(item_val).expect("valid RegistryItem");
            assert_eq!(item.name, theme.name);
            assert_eq!(item.item_type, RegistryItemType::RegistryTheme);
            let vars = item.css_vars.expect("css_vars");
            let light = vars.light.expect("light");
            let dark = vars.dark.expect("dark");
            assert!(!light.is_empty());
            assert!(!dark.is_empty());
            assert!(
                light
                    .get("primary")
                    .is_some_and(|v| v.starts_with("oklch("))
            );
            assert!(
                dark.get("primary")
                    .is_some_and(|v| v.starts_with("oklch("))
            );
        }

        let index = colors_index_json();
        assert_eq!(index.as_array().map(Vec::len), Some(7));
    }
}
