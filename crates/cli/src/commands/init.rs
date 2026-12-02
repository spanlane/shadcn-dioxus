use std::fs;

use anyhow::{Context, Result, bail};
use shadcn_dioxus_schema::{
    ComponentsJson, MenuAccent, MenuColor, decode_preset, is_safe_target,
};

use crate::SHADCN_BASE_CSS;
use crate::cli::{AddArgs, InitArgs};
use crate::commands::add;
use crate::commands::resolve_cwd;
use crate::config::{COMPONENTS_JSON_FILENAME, ResolvedPaths, save_config};
use crate::updaters::{ensure_mod_declarations, update_cargo_dependencies};

const DEFAULT_UTILS_RS: &str = r#"/// Merges Tailwind CSS classes, resolving conflicts via `tw_merge`.
pub fn cn(classes: &[&str]) -> String {
    tw_merge::merge::tw_merge_slice(classes)
}
"#;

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

    let mut config = ComponentsJson::default();
    config.style = args.style.clone();
    config.tailwind.base_color = args.base_color.clone();
    config.tailwind.css = args.css.clone();
    config.tailwind.css_variables = !args.no_css_variables;
    config.rtl = args.rtl;

    if let Some(alias) = &args.components_alias {
        config.aliases.components = alias.clone();
    }
    if let Some(alias) = &args.utils_alias {
        config.aliases.utils = alias.clone();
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

    if let Some(code) = &args.preset {
        let preset = decode_preset(code)
            .ok_or_else(|| anyhow::anyhow!("invalid preset code `{code}`"))?;
        config.style = preset.style;
        config.tailwind.base_color = preset.base_color;
        config.icon_library = Some(preset.icon_library);
        config.menu_color = parse_menu_color(&preset.menu_color);
        config.menu_accent = parse_menu_accent(&preset.menu_accent);
    }

    let paths = ResolvedPaths::from_config(&cwd, &config);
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

    // Write base Tailwind v4 stylesheet if missing or forced.
    if !paths.tailwind_css.exists() || args.force {
        if let Some(parent) = paths.tailwind_css.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create CSS directory {}", parent.display())
            })?;
        }
        fs::write(&paths.tailwind_css, SHADCN_BASE_CSS).with_context(|| {
            format!("failed to write base CSS to {}", paths.tailwind_css.display())
        })?;
    }

    let has_registry_source = args.registry.is_some()
        || std::env::var("SHADCN_REGISTRY_URL")
            .ok()
            .is_some_and(|v| !v.trim().is_empty());

    if has_registry_source || !args.components.is_empty() {
        let mut to_install = Vec::with_capacity(1 + args.components.len());
        if !args.components.iter().any(|c| c == "utils") {
            to_install.push("utils".to_string());
        }
        to_install.extend(args.components.clone());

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
