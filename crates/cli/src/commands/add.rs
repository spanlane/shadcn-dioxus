use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use shadcn_dioxus_schema::{RegistryItemFile, RegistryItemType, is_safe_target};

use crate::cli::AddArgs;
use crate::commands::init::{apply_registry_base_config, apply_registry_base_fonts};
use crate::commands::resolve_cwd;
use crate::config::{ResolvedPaths, kebab_to_snake_case, load_config, save_config};
use crate::fetcher::RegistryClient;
use crate::resolver::resolve_registry_tree;
use crate::transform_icons::{
    filter_icon_pack_cargo_dependencies, filter_icon_pack_dependencies,
};
use crate::transformers::TransformContext;
use crate::updaters::{
    FileAction, apply_file_updates, ensure_mod_declarations_with_ui_dir, format_unified_diff,
    plan_file_updates, resolve_env_file_path, update_cargo_dependencies_with_cargo,
    update_css_file, update_env_vars, update_fonts_from_items,
};

/// Executes `shadcn-dioxus add`.
pub fn run(args: AddArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let mut config = load_config(&cwd)?;
    let paths = ResolvedPaths::from_config(&cwd, &config);

    // Fail-closed safety check on configured Tailwind CSS path before any reads or writes.
    let cwd_str = cwd.to_string_lossy();
    if !is_safe_target(&config.tailwind.css, &cwd_str)
        || !is_safe_target(&paths.tailwind_css.to_string_lossy(), &cwd_str)
    {
        bail!(
            "refusing to update CSS outside project root: `{}`",
            config.tailwind.css
        );
    }

    // `--diff` and `--view` always imply dry-run with zero disk mutations.
    let dry_run = args.dry_run || args.diff.is_some() || args.view.is_some();

    let mut client = RegistryClient::new(&cwd, config.clone(), args.registry.clone(), args.proxy.clone());

    let mut requested: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    if args.all {
        let catalog = client.fetch_catalog(None)?;
        for item in catalog {
            if seen.insert(item.name.clone()) {
                requested.push(item.name);
            }
        }
    }
    for comp in &args.components {
        let trimmed = comp.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
            requested.push(trimmed.to_string());
        }
    }

    if requested.is_empty() {
        bail!("no components specified. Pass one or more component names or `--all`.");
    }

    let tree = resolve_registry_tree(&mut client, &requested)?;

    let existing_css = if paths.tailwind_css.exists() {
        fs::read_to_string(&paths.tailwind_css).with_context(|| {
            format!("failed to read CSS file {}", paths.tailwind_css.display())
        })?
    } else {
        String::new()
    };
    let transform_ctx = TransformContext::new(config.clone(), existing_css);

    let files = apply_custom_path_override(&cwd, &tree.files, args.path.as_deref())?;
    let plans = plan_file_updates(&cwd, &config, &files, &transform_ctx, args.overwrite)?;

    if let Some(filter) = &args.diff {
        let mut printed_any = false;
        for plan in &plans {
            if !filter.is_empty() && !plan.relative_display.contains(filter.as_str()) {
                continue;
            }
            let old = plan.old_content.as_deref().unwrap_or("");
            let diff = format_unified_diff(&plan.relative_display, old, &plan.new_content);
            if !diff.is_empty() {
                print!("{diff}");
                printed_any = true;
            }
        }
        if !printed_any && !args.silent {
            println!("No differences found.");
        }
        return Ok(());
    }

    if let Some(filter) = &args.view {
        let mut matched = 0usize;
        for plan in &plans {
            if !filter.is_empty() && !plan.relative_display.contains(filter.as_str()) {
                continue;
            }
            println!("=== {} ===", plan.relative_display);
            print!("{}", plan.new_content);
            if !plan.new_content.ends_with('\n') {
                println!();
            }
            matched += 1;
        }
        if matched == 0 && !args.silent {
            println!("No matching files to view.");
        }
        return Ok(());
    }

    let overwrite_css_vars = tree.items.iter().any(|item| {
        matches!(
            item.item_type,
            RegistryItemType::RegistryTheme
                | RegistryItemType::RegistryStyle
                | RegistryItemType::RegistryBase
        )
    });

    let base_source_spec = requested
        .iter()
        .find(|spec| spec.contains("preset="))
        .map(String::as_str);

    let effective_deps = filter_icon_pack_dependencies(
        config.icon_library.as_deref(),
        &tree.items,
        &tree.dependencies,
    );
    let effective_cargo_deps = filter_icon_pack_cargo_dependencies(
        config.icon_library.as_deref(),
        &tree.items,
        &tree.cargo_dependencies,
    );

    if dry_run {
        if !args.silent {
            println!("Dry run summary (no files written):");
            for plan in &plans {
                let label = match plan.action {
                    FileAction::Create => "create",
                    FileAction::Update => "update",
                    FileAction::SkipIdentical => "skip (identical)",
                    FileAction::SkipExists => "skip (exists)",
                };
                println!("  [{label}] {}", plan.relative_display);
            }

            let cargo_path = cwd.join("Cargo.toml");
            if cargo_path.exists()
                && (!effective_deps.is_empty()
                    || !tree.dev_dependencies.is_empty()
                    || !effective_cargo_deps.is_empty())
            {
                let cargo_report = update_cargo_dependencies_with_cargo(
                    &cargo_path,
                    &effective_deps,
                    &tree.dev_dependencies,
                    &effective_cargo_deps,
                    args.no_deps_install,
                    true,
                )?;
                for (name, ver) in &cargo_report.added_deps {
                    println!("  [cargo dep] {name} = \"{ver}\"");
                }
                for name in &cargo_report.updated_deps {
                    println!("  [cargo dep update] {name}");
                }
                for (name, ver) in &cargo_report.added_dev_deps {
                    println!("  [cargo dev-dep] {name} = \"{ver}\"");
                }
            }

            let css_report = update_css_file(
                &paths.tailwind_css,
                &tree.css_vars,
                &tree.css,
                overwrite_css_vars,
                true,
            )?;
            if css_report.changed {
                println!("  [css] update {}", paths.tailwind_css.display());
            }

            if !tree.fonts.is_empty() {
                let font_report = update_fonts_from_items(&paths.tailwind_css, &tree.fonts, true)?;
                if font_report.changed {
                    println!("  [fonts] update {}", paths.tailwind_css.display());
                }
            }

            for item in &tree.items {
                if item.item_type == RegistryItemType::RegistryBase
                    && apply_registry_base_fonts(&paths.tailwind_css, item, base_source_spec, true)?
                {
                    println!("  [fonts] update {}", paths.tailwind_css.display());
                }
            }

            if !tree.env_vars.is_empty() {
                let env_path = resolve_env_file_path(&cwd);
                let env_report = update_env_vars(&env_path, &tree.env_vars, true)?;
                for (key, _) in &env_report.added {
                    println!("  [env] add {key} to {}", env_report.env_path.display());
                }
            }
        }
        return Ok(());
    }

    let file_report = apply_file_updates(&plans, false)?;

    // Ensure `mod.rs` declarations for every written or existing `.rs` file.
    let mut mod_updates_count = 0usize;
    for plan in &plans {
        if matches!(
            plan.action,
            FileAction::Create | FileAction::Update | FileAction::SkipIdentical
        ) {
            let updates = ensure_mod_declarations_with_ui_dir(
                &cwd,
                &paths.src_root,
                Some(&paths.ui),
                &plan.target_path,
                false,
            )?;
            mod_updates_count += updates.len();
        }
    }

    // Apply `registry:base` config patches to components.json when present.
    let mut config_updated = false;
    for item in &tree.items {
        if item.item_type == RegistryItemType::RegistryBase
            && apply_registry_base_config(&mut config, item)
        {
            config_updated = true;
        }
    }
    if config_updated {
        save_config(&cwd, &config)?;
    }

    // Update Cargo.toml dependencies if present.
    let cargo_path = cwd.join("Cargo.toml");
    let cargo_report = if cargo_path.exists()
        && (!effective_deps.is_empty()
            || !tree.dev_dependencies.is_empty()
            || !effective_cargo_deps.is_empty())
    {
        Some(update_cargo_dependencies_with_cargo(
            &cargo_path,
            &effective_deps,
            &tree.dev_dependencies,
            &effective_cargo_deps,
            args.no_deps_install,
            false,
        )?)
    } else {
        None
    };

    // Update Tailwind v4 CSS if item provides cssVars or css tree.
    let css_report = update_css_file(
        &paths.tailwind_css,
        &tree.css_vars,
        &tree.css,
        overwrite_css_vars,
        false,
    )?;

    let mut base_fonts_written = false;
    for item in &tree.items {
        if item.item_type == RegistryItemType::RegistryBase
            && apply_registry_base_fonts(&paths.tailwind_css, item, base_source_spec, false)?
        {
            base_fonts_written = true;
        }
    }

    let font_report = if !tree.fonts.is_empty() {
        Some(update_fonts_from_items(
            &paths.tailwind_css,
            &tree.fonts,
            false,
        )?)
    } else {
        None
    };

    let env_report = if !tree.env_vars.is_empty() {
        let env_path = resolve_env_file_path(&cwd);
        Some(update_env_vars(&env_path, &tree.env_vars, false)?)
    } else {
        None
    };

    if !args.silent {
        println!(
            "Added {} item(s): {} created, {} updated, {} identical, {} skipped.",
            tree.items.len(),
            file_report.created.len(),
            file_report.updated.len(),
            file_report.skipped_identical.len(),
            file_report.skipped_existing.len()
        );
        if mod_updates_count > 0 {
            println!("  updated {mod_updates_count} mod.rs declaration(s)");
        }
        if let Some(report) = &cargo_report
            && report.written {
                println!(
                    "  updated Cargo.toml ({} dep(s), {} dev-dep(s))",
                    report.added_deps.len(),
                    report.added_dev_deps.len()
                );
            }
        if css_report.written {
            println!("  updated CSS {}", paths.tailwind_css.display());
        }
        if base_fonts_written
            || font_report.as_ref().is_some_and(|report| report.written)
        {
            println!("  updated fonts in {}", paths.tailwind_css.display());
        }
        if let Some(report) = &env_report
            && report.written {
                println!(
                    "  updated {} ({} var(s) added, {} existing skipped)",
                    report.env_path.display(),
                    report.added.len(),
                    report.skipped_existing.len()
                );
            }
        if !tree.docs.trim().is_empty() {
            println!("\n{}", tree.docs.trim());
        }
    }

    Ok(())
}

fn apply_custom_path_override(
    project_root: &Path,
    files: &[RegistryItemFile],
    custom_path: Option<&Path>,
) -> Result<Vec<RegistryItemFile>> {
    let Some(custom_dir) = custom_path else {
        return Ok(files.to_vec());
    };

    let root_str = project_root.to_string_lossy();
    let custom_dir_str = custom_dir.to_string_lossy();
    if !is_safe_target(&custom_dir_str, &root_str) {
        bail!("unsafe --path override rejected: `{custom_dir_str}`");
    }

    let mut out = Vec::with_capacity(files.len());
    for file in files {
        let mut cloned = file.clone();
        if cloned.target.is_none() {
            if !is_safe_target(&cloned.path, &root_str) {
                bail!("unsafe registry file path rejected: `{}`", cloned.path);
            }
            let file_name = Path::new(&cloned.path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| cloned.path.clone());
            let normalized_name = if let Some(stem) = file_name.strip_suffix(".rs") {
                format!("{}.rs", kebab_to_snake_case(stem))
            } else {
                file_name
            };
            let target = custom_dir.join(normalized_name);
            cloned.target = Some(target.to_string_lossy().replace('\\', "/"));
        }
        out.push(cloned);
    }

    Ok(out)
}
