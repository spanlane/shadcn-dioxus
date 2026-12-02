use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use shadcn_dioxus_schema::{
    FontSpec, RegistryItem, RegistryItemType, font_css_family, google_fonts_url,
};

use crate::updaters::update_css::upsert_block_declarations;

/// Result of planning or applying a Google Fonts + `@theme inline` CSS update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontUpdateReport {
    pub updated_content: String,
    pub changed: bool,
    pub written: bool,
    pub import_url: Option<String>,
}

/// Pure transformation applying a Google Fonts `@import` (ordered before `@import "tailwindcss";`)
/// and `@theme inline` font custom properties idempotently.
pub fn transform_fonts_css(
    existing: &str,
    import_url: Option<&str>,
    theme_font_vars: &BTreeMap<String, String>,
) -> String {
    let trimmed_url = import_url.map(str::trim).filter(|u| !u.is_empty());
    if trimmed_url.is_none() && theme_font_vars.is_empty() {
        return existing.to_string();
    }

    let mut css = existing.to_string();

    if let Some(url) = trimmed_url {
        let import_stmt = format!(r#"@import url("{url}");"#);
        css = upsert_google_fonts_import(&css, &import_stmt);
    }

    if !theme_font_vars.is_empty() {
        css = upsert_block_declarations(&css, "@theme inline", theme_font_vars, true);
    }

    if !css.is_empty() && !css.ends_with('\n') {
        css.push('\n');
    }

    css
}

/// Updates a Tailwind v4 CSS file with Google Fonts `@import` and `@theme inline`
/// declarations for a preset's `font` and `font_heading`.
pub fn update_fonts_for_preset(
    css_path: &Path,
    font: &str,
    font_heading: &str,
    dry_run: bool,
) -> Result<FontUpdateReport> {
    let import_url = google_fonts_url(font, font_heading);

    let mut theme_font_vars = BTreeMap::new();
    theme_font_vars.insert("--font-sans".to_string(), font_css_family(font).to_string());
    let heading_value = if font_heading == "inherit" || font_heading.trim().is_empty() {
        "var(--font-sans)".to_string()
    } else {
        font_css_family(font_heading).to_string()
    };
    theme_font_vars.insert("--font-heading".to_string(), heading_value);

    apply_fonts_update(css_path, import_url, &theme_font_vars, dry_run)
}

/// Updates a Tailwind v4 CSS file from one or more `registry:font` items.
pub fn update_fonts_from_items(
    css_path: &Path,
    font_items: &[RegistryItem],
    dry_run: bool,
) -> Result<FontUpdateReport> {
    let mut theme_font_vars = BTreeMap::new();
    let mut family_specs: Vec<String> = Vec::new();

    for item in font_items {
        if item.item_type != RegistryItemType::RegistryFont && item.font.is_none() {
            continue;
        }
        let Some(font) = &item.font else {
            continue;
        };

        let var_name = normalize_css_var_name(&font.variable);
        if !var_name.is_empty() && !font.family.trim().is_empty() {
            theme_font_vars.insert(var_name, font.family.trim().to_string());
        }

        if font.provider.eq_ignore_ascii_case("google") {
            if let Some(spec) = google_family_spec_from_font_spec(font) {
                if !family_specs.contains(&spec) {
                    family_specs.push(spec);
                }
            }
        }
    }

    let import_url = if family_specs.is_empty() {
        None
    } else {
        let query = family_specs
            .into_iter()
            .map(|spec| format!("family={spec}"))
            .collect::<Vec<_>>()
            .join("&");
        Some(format!(
            "https://fonts.googleapis.com/css2?{query}&display=swap"
        ))
    };

    apply_fonts_update(css_path, import_url, &theme_font_vars, dry_run)
}

fn apply_fonts_update(
    css_path: &Path,
    import_url: Option<String>,
    theme_font_vars: &BTreeMap<String, String>,
    dry_run: bool,
) -> Result<FontUpdateReport> {
    let existing = if css_path.exists() {
        fs::read_to_string(css_path)
            .with_context(|| format!("failed to read CSS file {}", css_path.display()))?
    } else {
        String::new()
    };

    let updated_content = transform_fonts_css(&existing, import_url.as_deref(), theme_font_vars);
    let changed = updated_content != existing;
    let mut written = false;

    if changed && !dry_run {
        if let Some(parent) = css_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create directory {}", parent.display())
                })?;
            }
        }
        fs::write(css_path, &updated_content)
            .with_context(|| format!("failed to write CSS file {}", css_path.display()))?;
        written = true;
    }

    Ok(FontUpdateReport {
        updated_content,
        changed,
        written,
        import_url,
    })
}

fn upsert_google_fonts_import(css: &str, import_stmt: &str) -> String {
    // 1. Replace an existing Google Fonts @import line in-place (preserving exact position).
    let mut offset = 0;
    for line in css.split_inclusive('\n') {
        if is_google_fonts_import_line(line) {
            let line_no_nl = line.trim_end_matches(&['\r', '\n'][..]);
            if line_no_nl.trim() == import_stmt {
                return css.to_string();
            }
            let newline_suffix = &line[line_no_nl.len()..];
            let mut out = String::with_capacity(css.len() + import_stmt.len());
            out.push_str(&css[..offset]);
            out.push_str(import_stmt);
            if newline_suffix.is_empty() {
                out.push('\n');
            } else {
                out.push_str(newline_suffix);
            }
            out.push_str(&css[offset + line.len()..]);
            return out;
        }
        offset += line.len();
    }

    // 2. Insert immediately BEFORE `@import "tailwindcss";` if present.
    offset = 0;
    for line in css.split_inclusive('\n') {
        if is_tailwindcss_import_line(line) {
            let mut out = String::with_capacity(css.len() + import_stmt.len() + 1);
            out.push_str(&css[..offset]);
            out.push_str(import_stmt);
            out.push('\n');
            out.push_str(&css[offset..]);
            return out;
        }
        offset += line.len();
    }

    // 3. Otherwise insert after `@charset` if present.
    offset = 0;
    for line in css.split_inclusive('\n') {
        if line.trim_start().starts_with("@charset") {
            let insert_at = offset + line.len();
            let mut out = String::with_capacity(css.len() + import_stmt.len() + 2);
            out.push_str(&css[..insert_at]);
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(import_stmt);
            out.push('\n');
            out.push_str(&css[insert_at..]);
            return out;
        }
        offset += line.len();
    }

    // 4. Otherwise place at the top of the file.
    if css.trim().is_empty() {
        format!("{import_stmt}\n")
    } else {
        format!("{import_stmt}\n{css}")
    }
}

fn is_google_fonts_import_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with("@import") && trimmed.contains("fonts.googleapis.com/css")
}

fn is_tailwindcss_import_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with("@import")
        && (trimmed.contains("\"tailwindcss\"") || trimmed.contains("'tailwindcss'"))
}

fn normalize_css_var_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        String::new()
    } else if trimmed.starts_with("--") {
        trimmed.to_string()
    } else {
        format!("--{trimmed}")
    }
}

fn google_family_spec_from_font_spec(font: &FontSpec) -> Option<String> {
    let raw_name = if !font.import.trim().is_empty() {
        font.import.trim()
    } else {
        font.family
            .split(',')
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches(&['\'', '"'][..])
    };
    let encoded_family = raw_name
        .replace('_', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("+");
    if encoded_family.is_empty() {
        return None;
    }

    let weights: Vec<&str> = font
        .weight
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .collect();

    if weights.is_empty() {
        Some(encoded_family)
    } else {
        Some(format!("{encoded_family}:wght@{}", weights.join(";")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn inserts_google_fonts_before_tailwindcss_and_is_idempotent() {
        let dir = TempDir::new().unwrap();
        let css_path = dir.path().join("input.css");
        fs::write(
            &css_path,
            "@import \"tailwindcss\";\n\n:root {\n  --background: white;\n}\n",
        )
        .unwrap();

        let first = update_fonts_for_preset(&css_path, "inter", "inherit", false).unwrap();
        assert!(first.changed);
        assert!(first.written);
        assert_eq!(
            first.import_url.as_deref(),
            Some("https://fonts.googleapis.com/css2?family=Inter:wght@100..900&display=swap")
        );

        let gf_pos = first
            .updated_content
            .find("fonts.googleapis.com/css2")
            .unwrap();
        let tw_pos = first
            .updated_content
            .find("@import \"tailwindcss\";")
            .unwrap();
        assert!(
            gf_pos < tw_pos,
            "Google Fonts @import must precede @import \"tailwindcss\""
        );
        assert!(first.updated_content.contains("--font-sans: 'Inter'"));
        assert!(first.updated_content.contains("--font-heading: var(--font-sans);"));

        // Second run is a strict no-op
        let second = update_fonts_for_preset(&css_path, "inter", "inherit", false).unwrap();
        assert!(!second.changed);
        assert!(!second.written);
        assert_eq!(second.updated_content, first.updated_content);
    }

    #[test]
    fn font_swap_replaces_existing_google_fonts_import_without_duplicating() {
        let dir = TempDir::new().unwrap();
        let css_path = dir.path().join("input.css");
        fs::write(&css_path, "@import \"tailwindcss\";\n").unwrap();

        let _ = update_fonts_for_preset(&css_path, "inter", "inherit", false).unwrap();
        let swapped = update_fonts_for_preset(&css_path, "geist", "playfair-display", false)
            .unwrap();

        assert!(swapped.changed);
        assert!(swapped.written);
        assert_eq!(
            swapped
                .updated_content
                .matches("fonts.googleapis.com/css2")
                .count(),
            1
        );
        assert!(swapped.updated_content.contains("family=Geist:wght@100..900"));
        assert!(
            swapped
                .updated_content
                .contains("family=Playfair+Display:wght@400..900")
        );
        assert!(!swapped.updated_content.contains("family=Inter"));
        assert!(swapped.updated_content.contains("--font-sans: 'Geist'"));
        assert!(
            swapped
                .updated_content
                .contains("--font-heading: 'Playfair Display'")
        );
    }

    #[test]
    fn respects_charset_ordering_when_no_tailwind_import_exists() {
        let initial = "@charset \"UTF-8\";\nbody { color: black; }\n";
        let vars = BTreeMap::from([("--font-sans".to_string(), "'Inter', sans-serif".to_string())]);
        let out = transform_fonts_css(
            initial,
            Some("https://fonts.googleapis.com/css2?family=Inter&display=swap"),
            &vars,
        );
        let charset_pos = out.find("@charset").unwrap();
        let import_pos = out.find("@import url(").unwrap();
        let body_pos = out.find("body {").unwrap();
        assert!(charset_pos < import_pos);
        assert!(import_pos < body_pos);
    }

    #[test]
    fn update_fonts_from_items_builds_url_and_theme_vars_and_respects_dry_run() {
        let dir = TempDir::new().unwrap();
        let css_path = dir.path().join("app.css");
        fs::write(&css_path, "@import \"tailwindcss\";\n").unwrap();

        let mut sans = RegistryItem::new("font-dm-sans", RegistryItemType::RegistryFont);
        sans.font = Some(FontSpec {
            family: "'DM Sans', sans-serif".to_string(),
            provider: "google".to_string(),
            import: "DM_Sans".to_string(),
            variable: "--font-sans".to_string(),
            weight: Some(vec!["400".to_string(), "700".to_string()]),
            subsets: Some(vec!["latin".to_string()]),
            selector: None,
            dependency: None,
        });

        let mut mono = RegistryItem::new("font-jetbrains-mono", RegistryItemType::RegistryFont);
        mono.font = Some(FontSpec {
            family: "'JetBrains Mono', monospace".to_string(),
            provider: "google".to_string(),
            import: "JetBrains_Mono".to_string(),
            variable: "font-mono".to_string(),
            weight: None,
            subsets: None,
            selector: None,
            dependency: None,
        });

        let dry = update_fonts_from_items(&css_path, &[sans.clone(), mono.clone()], true).unwrap();
        assert!(dry.changed);
        assert!(!dry.written);
        assert_eq!(
            dry.import_url.as_deref(),
            Some(
                "https://fonts.googleapis.com/css2?family=DM+Sans:wght@400;700&family=JetBrains+Mono&display=swap"
            )
        );
        assert!(dry.updated_content.contains("--font-sans: 'DM Sans', sans-serif;"));
        assert!(dry.updated_content.contains("--font-mono: 'JetBrains Mono', monospace;"));
        assert_eq!(fs::read_to_string(&css_path).unwrap(), "@import \"tailwindcss\";\n");

        let applied = update_fonts_from_items(&css_path, &[sans, mono], false).unwrap();
        assert!(applied.changed);
        assert!(applied.written);
        assert_eq!(fs::read_to_string(&css_path).unwrap(), applied.updated_content);
    }
}
