use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::Value;
use shadcn_dioxus_schema::{
    ComponentsJson, MenuAccent, MenuColor, RegistryItem, RegistryItemCssVars, RegistryItemType,
    ThemeDef, decode_preset, find_theme, is_local_file, is_preset_code, is_safe_target, is_url,
    resolve_theme_vars,
};

use crate::SHADCN_BASE_CSS;
use crate::cli::{AddArgs, InitArgs, InitTemplate};
use crate::commands::add;
use crate::commands::resolve_cwd;
use crate::config::{COMPONENTS_JSON_FILENAME, ResolvedPaths, load_config, save_config};
use crate::fetcher::RegistryClient;
use crate::transformers::TransformContext;
use crate::updaters::{
    FileAction, apply_file_updates, ensure_mod_declarations, ensure_mod_declarations_with_ui_dir,
    plan_file_updates,
    resolve_env_file_path, update_cargo_dependencies, update_cargo_dependencies_with_cargo,
    update_css_file, update_env_vars, update_fonts_for_preset, update_fonts_from_items,
};

const DEFAULT_UTILS_RS: &str = include_str!("../../assets/utils.rs");

/// Executes `shadcn-dioxus init` (alias `create`).
pub fn run(args: InitArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let cfg_path = cwd.join(COMPONENTS_JSON_FILENAME);

    if cfg_path.exists() {
        if args.force {
            let backup_path = cwd.join(format!("{COMPONENTS_JSON_FILENAME}.bak"));
            fs::copy(&cfg_path, &backup_path).with_context(|| {
                format!(
                    "failed to back up existing {} to {}",
                    cfg_path.display(),
                    backup_path.display()
                )
            })?;
        } else {
            bail!(
                "{COMPONENTS_JSON_FILENAME} already exists at {}. Pass --force to overwrite.",
                cfg_path.display()
            );
        }
    }

    let mut config = ComponentsJson {
        style: args.style.clone(),
        rtl: args.rtl,
        ..Default::default()
    };
    config.tailwind.base_color = args.base_color.clone();
    config.tailwind.css = args.css.clone();
    config.tailwind.css_variables = !args.no_css_variables;

    if let Some(alias) = &args.components_alias {
        config.aliases.components = alias.clone();
    }
    if let Some(alias) = &args.utils_alias {
        config.aliases.utils = alias.clone();
    } else {
        let src_root_rel = config
            .aliases
            .src_root
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("src");
        if cwd.join(src_root_rel).join("lib.rs").is_file() {
            config.aliases.utils = "crate::utils".to_string();
        }
    }
    if let Some(alias) = &args.ui_alias {
        config.aliases.ui = Some(alias.clone());
    }
    if let Some(alias) = &args.hooks_alias {
        config.aliases.hooks = Some(alias.clone());
    }
    if let Some(alias) = &args.lib_alias {
        config.aliases.lib = Some(alias.clone());
    }

    let decoded_preset = if let Some(code) = &args.preset {
        let preset = decode_preset(code)
            .ok_or_else(|| anyhow::anyhow!("invalid preset code `{code}`"))?;
        config.style = preset.style.clone();
        config.tailwind.base_color = preset.base_color.clone();
        config.icon_library = Some(preset.icon_library.clone());
        config.menu_color = parse_menu_color(&preset.menu_color);
        config.menu_accent = parse_menu_accent(&preset.menu_accent);
        Some(preset)
    } else {
        None
    };

    if args.template.is_some() {
        let normalized_css = config
            .tailwind
            .css
            .trim()
            .trim_start_matches("./")
            .replace('\\', "/");
        if normalized_css == "assets/tailwind.css" {
            bail!(
                "refusing to use `{}` as Tailwind input CSS with `--template` because `Dioxus.toml` writes compiled output to `assets/tailwind.css`; pass a different `--css` path such as `assets/input.css`",
                config.tailwind.css
            );
        }
    }

    let mut paths = ResolvedPaths::from_config(&cwd, &config);
    let cwd_str = cwd.to_string_lossy();
    if !is_safe_target(&config.tailwind.css, &cwd_str)
        || !is_safe_target(&paths.tailwind_css.to_string_lossy(), &cwd_str)
    {
        bail!(
            "refusing to write CSS outside project root: `{}`",
            config.tailwind.css
        );
    }
    if !is_safe_target(&paths.utils.to_string_lossy(), &cwd_str) {
        bail!(
            "refusing to write utils outside project root: `{}`",
            paths.utils.display()
        );
    }

    let saved_cfg_path = save_config(&cwd, &config)?;

    // Write or merge base Tailwind v4 stylesheet.
    if !paths.tailwind_css.exists() || args.force {
        if let Some(parent) = paths.tailwind_css.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create CSS directory {}", parent.display())
            })?;
        }
        fs::write(&paths.tailwind_css, SHADCN_BASE_CSS).with_context(|| {
            format!("failed to write base CSS to {}", paths.tailwind_css.display())
        })?;
    } else {
        let existing_css = fs::read_to_string(&paths.tailwind_css).with_context(|| {
            format!("failed to read existing CSS file {}", paths.tailwind_css.display())
        })?;
        let merged_css = merge_shadcn_base_css(&existing_css);
        if merged_css != existing_css {
            fs::write(&paths.tailwind_css, merged_css).with_context(|| {
                format!("failed to merge base CSS into {}", paths.tailwind_css.display())
            })?;
        }
    }

    // Apply --preset theme variables & Google Fonts, or non-neutral --base-color theme variables.
    if let Some(preset) = &decoded_preset {
        let resolved = resolve_theme_vars(preset);
        let css_vars = RegistryItemCssVars {
            theme: Some(resolved.theme),
            light: Some(resolved.light),
            dark: Some(resolved.dark),
        };
        update_css_file(&paths.tailwind_css, &css_vars, &BTreeMap::new(), true, false)?;
        update_fonts_for_preset(&paths.tailwind_css, &preset.font, &preset.font_heading, false)?;
    } else if config.tailwind.base_color != "neutral"
        && let Some(theme_def) = find_theme(&config.tailwind.base_color)
    {
        let css_vars = RegistryItemCssVars {
            theme: None,
            light: Some(ThemeDef::entries_to_map(theme_def.light)),
            dark: Some(ThemeDef::entries_to_map(theme_def.dark)),
        };
        update_css_file(&paths.tailwind_css, &css_vars, &BTreeMap::new(), true, false)?;
    }

    if let Some(template) = args.template {
        scaffold_template(&cwd, &paths, &config, template, args.force)?;
    }

    let has_registry_source = args.registry.is_some()
        || std::env::var("SHADCN_REGISTRY_URL")
            .ok()
            .is_some_and(|v| !v.trim().is_empty());

    if has_registry_source || !args.components.is_empty() {
        let mut base_items: Vec<(String, RegistryItem)> = Vec::new();
        let mut remaining_components: Vec<String> = Vec::new();

        if !args.components.is_empty() {
            let mut probe_client = RegistryClient::new(
                &cwd,
                config.clone(),
                args.registry.clone(),
                args.proxy.clone(),
            );
            let mut direct_specs: Vec<String> = Vec::new();
            let mut other_specs: Vec<String> = Vec::new();

            for comp in &args.components {
                let trimmed = comp.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if is_url(trimmed) || is_local_file(trimmed) {
                    direct_specs.push(trimmed.to_string());
                } else {
                    other_specs.push(trimmed.to_string());
                }
            }

            for spec in direct_specs {
                let (item, _) = probe_client.fetch_item(&spec)?;
                if item.item_type == RegistryItemType::RegistryBase {
                    base_items.push((spec, item));
                } else {
                    remaining_components.push(spec);
                }
            }

            if base_items.is_empty() {
                for spec in other_specs {
                    if let Ok((item, _)) = probe_client.fetch_item(&spec)
                        && item.item_type == RegistryItemType::RegistryBase
                    {
                        base_items.push((spec, item));
                    } else {
                        remaining_components.push(spec);
                    }
                }
            } else {
                remaining_components.extend(other_specs);
            }
        }

        let mut base_registry_deps: Vec<String> = Vec::new();
        if !base_items.is_empty() {
            for (spec, base_item) in &base_items {
                if apply_registry_base_config(&mut config, base_item) {
                    save_config(&cwd, &config)?;
                }
                paths = ResolvedPaths::from_config(&cwd, &config);

                let css_vars = base_item.css_vars.clone().unwrap_or_default();
                let css_tree = base_item.css.clone().unwrap_or_default();
                update_css_file(&paths.tailwind_css, &css_vars, &css_tree, true, false)?;

                apply_registry_base_fonts(&paths.tailwind_css, base_item, Some(spec), false)?;
                if base_item.font.is_some() {
                    update_fonts_from_items(
                        &paths.tailwind_css,
                        std::slice::from_ref(base_item),
                        false,
                    )?;
                }

                let cargo_path = cwd.join("Cargo.toml");
                let deps = base_item.dependencies.as_deref().unwrap_or(&[]);
                let dev_deps = base_item.dev_dependencies.as_deref().unwrap_or(&[]);
                let cargo_deps = base_item.cargo_dependencies.as_deref().unwrap_or(&[]);
                if cargo_path.exists()
                    && (!deps.is_empty() || !dev_deps.is_empty() || !cargo_deps.is_empty())
                {
                    update_cargo_dependencies_with_cargo(
                        &cargo_path,
                        deps,
                        dev_deps,
                        cargo_deps,
                        args.no_deps_install,
                        false,
                    )?;
                }

                if let Some(env_vars) = &base_item.env_vars
                    && !env_vars.is_empty()
                {
                    let env_path = resolve_env_file_path(&cwd);
                    update_env_vars(&env_path, env_vars, false)?;
                }

                if let Some(files) = &base_item.files
                    && !files.is_empty()
                {
                    let existing_css = if paths.tailwind_css.exists() {
                        fs::read_to_string(&paths.tailwind_css).with_context(|| {
                            format!("failed to read CSS file {}", paths.tailwind_css.display())
                        })?
                    } else {
                        String::new()
                    };
                    let transform_ctx = TransformContext::new(config.clone(), existing_css);
                    let plans =
                        plan_file_updates(&cwd, &config, files, &transform_ctx, args.force)?;
                    apply_file_updates(&plans, false)?;
                    for plan in &plans {
                        if matches!(
                            plan.action,
                            FileAction::Create | FileAction::Update | FileAction::SkipIdentical
                        ) {
                            ensure_mod_declarations_with_ui_dir(
                                &cwd,
                                &paths.src_root,
                                Some(&paths.ui),
                                &plan.target_path,
                                false,
                            )?;
                        }
                    }
                }

                if let Some(reg_deps) = &base_item.registry_dependencies {
                    for dep in reg_deps {
                        let trimmed = dep.trim();
                        if !trimmed.is_empty() {
                            base_registry_deps.push(trimmed.to_string());
                        }
                    }
                }
            }

            // Reload ComponentsJson after RegistryBase updates so sibling items inherit updated config.
            config = load_config(&cwd)?;
            paths = ResolvedPaths::from_config(&cwd, &config);
        }

        let mut to_install = Vec::with_capacity(1 + base_registry_deps.len() + remaining_components.len());
        let mut seen_install = HashSet::new();
        if !base_registry_deps.iter().any(|c| c == "utils")
            && !remaining_components.iter().any(|c| c == "utils")
            && seen_install.insert("utils".to_string())
        {
            to_install.push("utils".to_string());
        }
        for dep in base_registry_deps {
            if seen_install.insert(dep.clone()) {
                to_install.push(dep);
            }
        }
        for comp in remaining_components {
            if seen_install.insert(comp.clone()) {
                to_install.push(comp);
            }
        }

        if !to_install.is_empty() {
            let add_args = AddArgs {
                components: to_install,
                yes: args.yes || args.defaults,
                overwrite: args.force,
                cwd: Some(cwd.clone()),
                all: false,
                path: None,
                silent: args.silent,
                dry_run: false,
                diff: None,
                view: None,
                no_deps_install: args.no_deps_install,
                skip_preflight: args.skip_preflight,
                proxy: args.proxy.clone(),
                registry: args.registry.clone(),
            };
            add::run(add_args)?;
        }
    } else {
        // Offline scaffold when no registry override or components were requested.
        if !paths.utils.exists() || args.force {
            if let Some(parent) = paths.utils.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create utils directory {}", parent.display())
                })?;
            }
            fs::write(&paths.utils, DEFAULT_UTILS_RS).with_context(|| {
                format!("failed to scaffold utils at {}", paths.utils.display())
            })?;
        }
        ensure_mod_declarations(&cwd, &paths.src_root, &paths.utils, false)?;

        let cargo_toml = cwd.join("Cargo.toml");
        if cargo_toml.exists() {
            update_cargo_dependencies(
                &cargo_toml,
                &["tw_merge@0.1".to_string()],
                &[],
                args.no_deps_install,
                false,
            )?;
        }
    }

    if !args.silent {
        println!("Initialized shadcn-dioxus in {}", cwd.display());
        println!("  config: {}", saved_cfg_path.display());
        println!("  css:    {}", paths.tailwind_css.display());
    }

    Ok(())
}

pub(crate) fn parse_menu_color(raw: &str) -> MenuColor {
    match raw {
        "inverted" => MenuColor::Inverted,
        "default-translucent" => MenuColor::DefaultTranslucent,
        "inverted-translucent" => MenuColor::InvertedTranslucent,
        _ => MenuColor::Default,
    }
}

pub(crate) fn parse_menu_accent(raw: &str) -> MenuAccent {
    match raw {
        "bold" => MenuAccent::Bold,
        _ => MenuAccent::Subtle,
    }
}

/// Applies `RegistryBase` `item.config` overrides onto `ComponentsJson`, returning `true` if modified.
pub(crate) fn apply_registry_base_config(config: &mut ComponentsJson, item: &RegistryItem) -> bool {
    let Some(Value::Object(map)) = &item.config else {
        return false;
    };

    let mut changed = false;

    if let Some(style) = map
        .get("style")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && config.style != style
    {
        config.style = style.to_string();
        changed = true;
    }

    let base_color = map
        .get("tailwind")
        .and_then(Value::as_object)
        .and_then(|tw| tw.get("baseColor").or_else(|| tw.get("base_color")))
        .and_then(Value::as_str)
        .or_else(|| {
            map.get("baseColor")
                .or_else(|| map.get("base_color"))
                .and_then(Value::as_str)
        })
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(bc) = base_color
        && config.tailwind.base_color != bc
    {
        config.tailwind.base_color = bc.to_string();
        changed = true;
    }

    if let Some(css_vars) = map
        .get("tailwind")
        .and_then(Value::as_object)
        .and_then(|tw| tw.get("cssVariables").or_else(|| tw.get("css_variables")))
        .and_then(Value::as_bool)
        && config.tailwind.css_variables != css_vars
    {
        config.tailwind.css_variables = css_vars;
        changed = true;
    }

    if let Some(icon_lib) = map
        .get("iconLibrary")
        .or_else(|| map.get("icon_library"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let next = Some(icon_lib.to_string());
        if config.icon_library != next {
            config.icon_library = next;
            changed = true;
        }
    }

    if let Some(mc) = map
        .get("menuColor")
        .or_else(|| map.get("menu_color"))
        .and_then(Value::as_str)
    {
        let next = parse_menu_color(mc);
        if config.menu_color != next {
            config.menu_color = next;
            changed = true;
        }
    }

    if let Some(ma) = map
        .get("menuAccent")
        .or_else(|| map.get("menu_accent"))
        .and_then(Value::as_str)
    {
        let next = parse_menu_accent(ma);
        if config.menu_accent != next {
            config.menu_accent = next;
            changed = true;
        }
    }

    if let Some(rtl) = map.get("rtl").and_then(Value::as_bool)
        && config.rtl != rtl
    {
        config.rtl = rtl;
        changed = true;
    }

    changed
}

/// Applies Google Fonts from a `RegistryBase` item's `meta.preset` (or `meta.font`, or URL `?preset=`).
pub(crate) fn apply_registry_base_fonts(
    css_path: &Path,
    item: &RegistryItem,
    source_spec: Option<&str>,
    dry_run: bool,
) -> Result<bool> {
    if let Some(meta) = &item.meta {
        if let Some(code) = meta.get("preset").and_then(Value::as_str)
            && is_preset_code(code)
            && let Some(preset) = decode_preset(code)
        {
            let report =
                update_fonts_for_preset(css_path, &preset.font, &preset.font_heading, dry_run)?;
            return Ok(report.changed);
        }
        if let Some(font) = meta
            .get("font")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let font_heading = meta
                .get("fontHeading")
                .or_else(|| meta.get("font_heading"))
                .and_then(Value::as_str)
                .unwrap_or("inherit");
            let report = update_fonts_for_preset(css_path, font, font_heading, dry_run)?;
            return Ok(report.changed);
        }
    }

    if let Some(spec) = source_spec
        && let Some(code) = extract_preset_query_param(spec)
        && is_preset_code(&code)
        && let Some(preset) = decode_preset(&code)
    {
        let report =
            update_fonts_for_preset(css_path, &preset.font, &preset.font_heading, dry_run)?;
        return Ok(report.changed);
    }

    Ok(false)
}

fn extract_preset_query_param(url: &str) -> Option<String> {
    let without_fragment = url.split('#').next().unwrap_or(url);
    let (_, query) = without_fragment.split_once('?')?;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == "preset"
            && !v.is_empty()
        {
            return Some(v.to_string());
        }
    }
    None
}

fn merge_shadcn_base_css(existing: &str) -> String {
    let has_tailwindcss = existing.lines().any(|line| {
        let trimmed = line.trim();
        trimmed.starts_with("@import")
            && (trimmed.contains("\"tailwindcss\"") || trimmed.contains("'tailwindcss'"))
    });
    let has_custom_variant = existing.contains("@custom-variant");
    let has_root = existing.contains(":root");

    if has_tailwindcss && has_custom_variant && has_root {
        return existing.to_string();
    }

    let mut extra_imports = Vec::new();
    let mut user_body = Vec::new();
    for line in existing.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("@import") {
            if trimmed.contains("\"tailwindcss\"") || trimmed.contains("'tailwindcss'") {
                continue;
            }
            extra_imports.push(line);
        } else {
            user_body.push(line);
        }
    }

    let mut out = String::new();
    for imp in extra_imports {
        out.push_str(imp);
        out.push('\n');
    }
    out.push_str(SHADCN_BASE_CSS);
    if !out.ends_with('\n') {
        out.push('\n');
    }

    let trimmed_body = user_body.join("\n");
    let trimmed_body = trimmed_body.trim();
    if !trimmed_body.is_empty() {
        out.push('\n');
        out.push_str(trimmed_body);
        out.push('\n');
    }

    out
}

fn scaffold_template(
    cwd: &Path,
    paths: &ResolvedPaths,
    config: &ComponentsJson,
    template: InitTemplate,
    force: bool,
) -> Result<()> {
    let cwd_str = cwd.to_string_lossy();
    let pkg_name = derive_package_name(cwd);

    let cargo_toml_path = cwd.join("Cargo.toml");
    let dioxus_toml_path = cwd.join("Dioxus.toml");
    let main_rs_path = paths.src_root.join("main.rs");
    let components_mod_path = paths.components.join("mod.rs");
    let tailwind_output_path = cwd.join("assets/tailwind.css");

    for path in [
        &cargo_toml_path,
        &dioxus_toml_path,
        &main_rs_path,
        &components_mod_path,
        &tailwind_output_path,
    ] {
        if !is_safe_target(&path.to_string_lossy(), &cwd_str) {
            bail!(
                "refusing to scaffold template file outside project root: `{}`",
                path.display()
            );
        }
    }

    let cargo_toml_content = render_template_cargo_toml(&pkg_name, template);
    let dioxus_toml_content = render_template_dioxus_toml(&pkg_name, &config.tailwind.css);
    let main_rs_content = render_template_main_rs(&pkg_name, template);
    let tailwind_output_content = format!(
        "/* Generated by Tailwind CSS (dx serve) from {} */\n",
        config.tailwind.css
    );

    for (path, content) in [
        (&cargo_toml_path, cargo_toml_content),
        (&dioxus_toml_path, dioxus_toml_content),
        (&main_rs_path, main_rs_content),
        (&tailwind_output_path, tailwind_output_content),
    ] {
        if !path.exists() || force {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create directory {}", parent.display())
                })?;
            }
            fs::write(path, content)
                .with_context(|| format!("failed to write template file {}", path.display()))?;
        }
    }

    if !components_mod_path.exists() {
        if let Some(parent) = components_mod_path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create directory {}", parent.display())
            })?;
        }
        fs::write(&components_mod_path, "// Component modules.\n").with_context(|| {
            format!(
                "failed to write components module {}",
                components_mod_path.display()
            )
        })?;
    }

    Ok(())
}

fn derive_package_name(cwd: &Path) -> String {
    let raw = cwd
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("shadcn-dioxus-app");

    let mut slug = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "shadcn-dioxus-app".to_string()
    } else if slug.as_bytes()[0].is_ascii_digit() {
        format!("app-{slug}")
    } else {
        slug
    }
}

fn render_template_cargo_toml(pkg_name: &str, template: InitTemplate) -> String {
    match template {
        InitTemplate::Web => format!(
            r#"[package]
name = "{pkg_name}"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = "0.8.0-alpha.4"
tw_merge = "0.1"
monoxus = "0.4.2"

[features]
default = ["web"]
web = ["dioxus/web"]
"#
        ),
        InitTemplate::Fullstack => format!(
            r#"[package]
name = "{pkg_name}"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = {{ version = "0.8.0-alpha.4", features = ["fullstack"] }}
tw_merge = "0.1"
monoxus = "0.4.2"

[features]
default = ["web"]
web = ["dioxus/web"]
server = ["dioxus/server"]
"#
        ),
        InitTemplate::Native => format!(
            r#"[package]
name = "{pkg_name}"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = "0.8.0-alpha.4"
tw_merge = "0.1"
monoxus = "0.4.2"
oxidase = "0.4.17"

[features]
default = ["native"]
native = ["dioxus/native", "monoxus/native", "oxidase/native"]

[patch.crates-io]
blitz-dom = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.16" }}
blitz-traits = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.16" }}
dioxus-native = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.16" }}
"#
        ),
    }
}

fn render_template_dioxus_toml(pkg_name: &str, tailwind_css: &str) -> String {
    format!(
        r#"[application]
name = "{pkg_name}"
asset_dir = "assets"
tailwind_input = "{tailwind_css}"
tailwind_output = "assets/tailwind.css"

[web.app]
title = "{pkg_name}"
"#
    )
}

fn render_template_main_rs(pkg_name: &str, template: InitTemplate) -> String {
    match template {
        InitTemplate::Web => format!(
            r#"mod components;
mod lib;

use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {{
    dioxus::launch(App);
}}

#[component]
fn App() -> Element {{
    rsx! {{
        document::Link {{ rel: "stylesheet", href: TAILWIND_CSS }}
        main {{ class: "min-h-screen bg-background text-foreground p-8",
            h1 {{ class: "text-2xl font-bold", "{pkg_name}" }}
        }}
    }}
}}
"#
        ),
        InitTemplate::Native => format!(
            r#"mod components;
mod lib;

use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[oxidase::main]
fn main() {{
    dioxus::launch(App);
}}

#[component]
fn App() -> Element {{
    rsx! {{
        document::Link {{ rel: "stylesheet", href: TAILWIND_CSS }}
        main {{ class: "min-h-screen bg-background text-foreground p-8",
            h1 {{ class: "text-2xl font-bold", "{pkg_name}" }}
        }}
    }}
}}
"#
        ),
        InitTemplate::Fullstack => format!(
            r#"mod components;
mod lib;

use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {{
    dioxus::launch(App);
}}

#[component]
fn App() -> Element {{
    let mut greeting = use_signal(String::new);

    rsx! {{
        document::Link {{ rel: "stylesheet", href: TAILWIND_CSS }}
        main {{ class: "min-h-screen bg-background text-foreground p-8 space-y-4",
            h1 {{ class: "text-2xl font-bold", "{pkg_name}" }}
            button {{
                class: "rounded-md bg-primary px-4 py-2 text-primary-foreground",
                onclick: move |_| async move {{
                    if let Ok(msg) = echo_server("hello".to_string()).await {{
                        greeting.set(msg);
                    }}
                }},
                "Call Server"
            }}
            if !greeting().is_empty() {{
                p {{ "{{greeting}}" }}
            }}
        }}
    }}
}}

#[server]
async fn echo_server(input: String) -> Result<String, ServerFnError> {{
    Ok(format!("server: {{input}}"))
}}
"#
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_template_omits_native_bootstrap_and_uses_monoxus_0_4_2() {
        let cargo_toml = render_template_cargo_toml("my-web-app", InitTemplate::Web);
        let main_rs = render_template_main_rs("my-web-app", InitTemplate::Web);

        assert!(cargo_toml.contains(r#"monoxus = "0.4.2""#));
        assert!(!cargo_toml.contains("oxidase"));
        assert!(!cargo_toml.contains("[patch.crates-io]"));
        assert!(!main_rs.contains("#[oxidase::main]"));
        assert!(main_rs.contains("fn main() {\n    dioxus::launch(App);\n}"));
    }

    #[test]
    fn fullstack_template_uses_monoxus_0_4_2_without_native_bootstrap() {
        let cargo_toml = render_template_cargo_toml("my-fs-app", InitTemplate::Fullstack);
        let main_rs = render_template_main_rs("my-fs-app", InitTemplate::Fullstack);

        assert!(cargo_toml.contains(r#"monoxus = "0.4.2""#));
        assert!(!cargo_toml.contains("oxidase"));
        assert!(!cargo_toml.contains("[patch.crates-io]"));
        assert!(!main_rs.contains("#[oxidase::main]"));
    }

    #[test]
    fn native_template_includes_oxidase_main_patches_and_monoxus_0_4_2() {
        let cargo_toml = render_template_cargo_toml("my-native-app", InitTemplate::Native);
        let main_rs = render_template_main_rs("my-native-app", InitTemplate::Native);

        assert!(cargo_toml.contains(r#"monoxus = "0.4.2""#));
        assert!(cargo_toml.contains(r#"oxidase = "0.4.17""#));
        assert!(
            cargo_toml.contains(r#"native = ["dioxus/native", "monoxus/native", "oxidase/native"]"#)
        );
        assert!(cargo_toml.contains("[patch.crates-io]"));
        assert_eq!(cargo_toml.matches("spanlane-main-v0.3.16").count(), 3);
        assert!(!cargo_toml.contains("spanlane/stylo"));
        assert!(main_rs.contains("#[oxidase::main]\nfn main() {\n    dioxus::launch(App);\n}"));
    }
}
