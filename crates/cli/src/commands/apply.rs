use std::collections::BTreeMap;
use std::fs;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::Value;
use shadcn_dioxus_schema::{
    CssTree, PresetConfig, RegistryItemCssVars, decode_preset, google_fonts_url, is_local_file,
    is_preset_code, is_safe_target, is_url, resolve_theme_vars,
};

use crate::cli::ApplyArgs;
use crate::commands::init::{parse_menu_accent, parse_menu_color};
use crate::commands::resolve_cwd;
use crate::config::{ResolvedPaths, load_config, save_config};
use crate::fetcher::RegistryClient;
use crate::updaters::{transform_fonts_css, update_css_file, update_fonts_for_preset};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ApplyTargets {
    theme: bool,
    font: bool,
}

#[derive(Debug, Clone)]
struct ResolvedPresetPayload {
    label: String,
    preset_config: Option<PresetConfig>,
    css_vars: RegistryItemCssVars,
    css: CssTree,
    font_url: Option<String>,
    url_only_override: Option<String>,
}

/// Executes `shadcn-dioxus apply`.
pub fn run(args: ApplyArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let mut config = load_config(&cwd)?;
    let paths = ResolvedPaths::from_config(&cwd, &config);

    let spec = match (&args.positional_preset, &args.preset) {
        (Some(_), Some(_)) => {
            bail!("cannot specify both positional <preset> and `--preset`")
        }
        (Some(p), None) | (None, Some(p)) => p.trim().to_string(),
        (None, None) => {
            bail!(
                "no preset specified. Pass a preset code, URL, or JSON path via `<preset>` or `--preset`."
            )
        }
    };
    if spec.is_empty() {
        bail!("preset specifier cannot be empty");
    }

    // Fail-closed safety check on configured Tailwind CSS path before any planning or writes.
    let cwd_str = cwd.to_string_lossy();
    if !is_safe_target(&config.tailwind.css, &cwd_str)
        || !is_safe_target(&paths.tailwind_css.to_string_lossy(), &cwd_str)
    {
        bail!(
            "refusing to update CSS outside project root: `{}`",
            config.tailwind.css
        );
    }

    let resolved = resolve_preset_payload(&cwd, &config, &spec, args.proxy.clone())?;

    let effective_only = args
        .only
        .as_deref()
        .or(resolved.url_only_override.as_deref());
    let targets = parse_only_targets(effective_only)?;

    let mut config_changed = false;
    let mut css_theme_changed = false;
    let mut font_changed = false;

    // Theme phase: update components.json metadata + CSS variables / rules.
    if targets.theme {
        if let Some(preset) = &resolved.preset_config {
            let next_icon_lib = Some(preset.icon_library.clone());
            let next_menu_color = parse_menu_color(&preset.menu_color);
            let next_menu_accent = parse_menu_accent(&preset.menu_accent);

            if config.style != preset.style
                || config.tailwind.base_color != preset.base_color
                || config.icon_library != next_icon_lib
                || config.menu_color != next_menu_color
                || config.menu_accent != next_menu_accent
            {
                config.style = preset.style.clone();
                config.tailwind.base_color = preset.base_color.clone();
                config.icon_library = next_icon_lib;
                config.menu_color = next_menu_color;
                config.menu_accent = next_menu_accent;
                config_changed = true;
            }

            if config_changed && !args.dry_run {
                save_config(&cwd, &config)?;
            }
        }

        let mut theme_only_vars = resolved.css_vars.clone();
        if !targets.font {
            if let Some(theme_map) = &mut theme_only_vars.theme {
                theme_map.retain(|k, _| {
                    let t = k.trim();
                    !t.starts_with("--font-") && !t.starts_with("font-")
                });
                if theme_map.is_empty() {
                    theme_only_vars.theme = None;
                }
            }
        }

        let css_report = update_css_file(
            &paths.tailwind_css,
            &theme_only_vars,
            &resolved.css,
            true,
            args.dry_run,
        )?;
        css_theme_changed = css_report.changed;
    }

    // Font phase: update Google Fonts @import and @theme inline font variables.
    if targets.font {
        if let Some(preset) = &resolved.preset_config {
            let font_report = update_fonts_for_preset(
                &paths.tailwind_css,
                &preset.font,
                &preset.font_heading,
                args.dry_run,
            )?;
            font_changed = font_report.changed;
        } else {
            let custom_font_vars = extract_custom_font_vars(&resolved.css_vars);
            if !custom_font_vars.is_empty() || resolved.font_url.is_some() {
                let existing = if paths.tailwind_css.exists() {
                    fs::read_to_string(&paths.tailwind_css).with_context(|| {
                        format!("failed to read CSS file {}", paths.tailwind_css.display())
                    })?
                } else {
                    String::new()
                };
                let updated = transform_fonts_css(
                    &existing,
                    resolved.font_url.as_deref(),
                    &custom_font_vars,
                );
                if updated != existing {
                    font_changed = true;
                    if !args.dry_run {
                        if let Some(parent) = paths.tailwind_css.parent() {
                            fs::create_dir_all(parent).with_context(|| {
                                format!("failed to create CSS directory {}", parent.display())
                            })?;
                        }
                        fs::write(&paths.tailwind_css, &updated).with_context(|| {
                            format!("failed to write CSS file {}", paths.tailwind_css.display())
                        })?;
                    }
                }
            }
        }
    }

    if !args.silent {
        if args.dry_run {
            println!("Dry run summary for preset `{}` (no files written):", resolved.label);
            if targets.theme {
                if config_changed {
                    println!("  [config] update components.json");
                }
                if css_theme_changed {
                    println!("  [theme]  update {}", paths.tailwind_css.display());
                }
            }
            if targets.font && font_changed {
                println!("  [font]   update {}", paths.tailwind_css.display());
            }
            if !config_changed && !css_theme_changed && !font_changed {
                println!("  (no changes)");
            }
        } else {
            println!("Applied preset `{}`.", resolved.label);
            if config_changed {
                println!("  updated components.json");
            }
            if css_theme_changed {
                println!("  updated theme CSS in {}", paths.tailwind_css.display());
            }
            if font_changed {
                println!("  updated fonts in {}", paths.tailwind_css.display());
            }
            if !config_changed && !css_theme_changed && !font_changed {
                println!("  already up to date");
            }
        }
    }

    Ok(())
}

fn parse_only_targets(raw: Option<&str>) -> Result<ApplyTargets> {
    let Some(raw) = raw else {
        return Ok(ApplyTargets {
            theme: true,
            font: true,
        });
    };

    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("--only cannot be empty (expected `theme`, `font`, or `theme,font`)");
    }

    let mut targets = ApplyTargets {
        theme: false,
        font: false,
    };

    for part in trimmed.split(',') {
        let token = part.trim().to_ascii_lowercase();
        match token.as_str() {
            "theme" => targets.theme = true,
            "font" | "fonts" => targets.font = true,
            other => {
                bail!(
                    "unknown --only target `{other}` (expected `theme`, `font`, `fonts`, or comma-separated `theme,font`)"
                );
            }
        }
    }

    if !targets.theme && !targets.font {
        bail!("--only must specify at least one target (`theme` or `font`)");
    }

    Ok(targets)
}

fn resolve_preset_payload(
    cwd: &std::path::Path,
    config: &shadcn_dioxus_schema::ComponentsJson,
    spec: &str,
    proxy: Option<String>,
) -> Result<ResolvedPresetPayload> {
    // 1. Offline Base62 preset code.
    if is_preset_code(spec) {
        let preset = decode_preset(spec)
            .ok_or_else(|| anyhow!("invalid preset code `{spec}`"))?;
        let resolved = resolve_theme_vars(&preset);
        let font_url = google_fonts_url(&preset.font, &preset.font_heading);
        return Ok(ResolvedPresetPayload {
            label: spec.to_string(),
            preset_config: Some(preset),
            css_vars: RegistryItemCssVars {
                theme: Some(resolved.theme),
                light: Some(resolved.light),
                dark: Some(resolved.dark),
            },
            css: BTreeMap::new(),
            font_url,
            url_only_override: None,
        });
    }

    // 2. Remote URL or local `.json` file.
    if is_url(spec) || is_local_file(spec) {
        let query_params = if is_url(spec) || spec.starts_with("file://") {
            parse_url_query_params(spec)
        } else {
            BTreeMap::new()
        };

        let mut client = RegistryClient::new(cwd, config.clone(), None, proxy);
        let raw = client
            .fetch_text(spec, &BTreeMap::new())
            .with_context(|| format!("failed to fetch preset payload from `{spec}`"))?;
        let json: Value = serde_json::from_str(&raw)
            .with_context(|| format!("failed to parse preset JSON from `{spec}`"))?;

        let preset_code = json
            .get("preset")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| query_params.get("preset").cloned());

        let preset_config = match &preset_code {
            Some(code) if is_preset_code(code) => Some(
                decode_preset(code)
                    .ok_or_else(|| anyhow!("invalid preset code `{code}` in `{spec}`"))?,
            ),
            Some(code) => bail!("invalid preset code `{code}` in `{spec}`"),
            None => None,
        };

        let mut css_vars: RegistryItemCssVars = match json.get("cssVars") {
            Some(val) => serde_json::from_value(val.clone())
                .with_context(|| format!("invalid `cssVars` payload in `{spec}`"))?,
            None => RegistryItemCssVars::default(),
        };

        let css: CssTree = match json.get("css") {
            Some(val) => serde_json::from_value(val.clone())
                .with_context(|| format!("invalid `css` payload in `{spec}`"))?,
            None => BTreeMap::new(),
        };

        let has_json_vars = css_vars.light.as_ref().is_some_and(|m| !m.is_empty())
            || css_vars.dark.as_ref().is_some_and(|m| !m.is_empty())
            || css_vars.theme.as_ref().is_some_and(|m| !m.is_empty());

        if !has_json_vars {
            if let Some(preset) = &preset_config {
                let resolved = resolve_theme_vars(preset);
                css_vars = RegistryItemCssVars {
                    theme: Some(resolved.theme),
                    light: Some(resolved.light),
                    dark: Some(resolved.dark),
                };
            } else if css.is_empty() {
                bail!(
                    "preset JSON `{spec}` must contain `cssVars`, `css`, or a valid `preset` code"
                );
            }
        }

        let font_url = preset_config
            .as_ref()
            .and_then(|p| google_fonts_url(&p.font, &p.font_heading));

        let url_only_override = query_params.get("only").cloned();

        return Ok(ResolvedPresetPayload {
            label: preset_code.unwrap_or_else(|| spec.to_string()),
            preset_config,
            css_vars,
            css,
            font_url,
            url_only_override,
        });
    }

    bail!(
        "invalid preset `{spec}`: expected a Base62 preset code (e.g. `b0`), URL, or `.json` file path"
    );
}

fn extract_custom_font_vars(css_vars: &RegistryItemCssVars) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(theme) = &css_vars.theme {
        for (k, v) in theme {
            let trimmed = k.trim();
            if trimmed.starts_with("--font-") {
                out.insert(trimmed.to_string(), v.clone());
            } else if trimmed.starts_with("font-") {
                out.insert(format!("--{trimmed}"), v.clone());
            }
        }
    }
    out
}

fn parse_url_query_params(url: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let without_fragment = url.split('#').next().unwrap_or(url);
    let Some((_, query)) = without_fragment.split_once('?') else {
        return out;
    };
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            if !k.is_empty() {
                out.insert(k.to_string(), v.to_string());
            }
        }
    }
    out
}
