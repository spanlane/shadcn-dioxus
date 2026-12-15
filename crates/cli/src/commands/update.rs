use std::collections::HashSet;
use std::fs;

use anyhow::{Context, Result, bail};
use shadcn_dioxus_schema::{RegistryItem, RegistryItemType, is_safe_target, merge_registry_items};

use crate::cli::UpdateArgs;
use crate::commands::resolve_cwd;
use crate::config::{ResolvedPaths, load_config, resolve_item_file_target};
use crate::fetcher::RegistryClient;
use crate::resolver::resolve_registry_tree;
use crate::transform_icons::{
    filter_icon_pack_cargo_dependencies, filter_icon_pack_dependencies,
};
use crate::transformers::TransformContext;
use crate::updaters::{
    FileAction, PlannedFileUpdate, apply_file_updates, ensure_mod_declarations_with_ui_dir,
    plan_file_updates,
    resolve_env_file_path, update_cargo_dependencies_with_cargo, update_css_file, update_env_vars,
    update_fonts_from_items,
};

struct CheckedItem {
    name: String,
    item: RegistryItem,
    plans: Vec<PlannedFileUpdate>,
    outdated: bool,
}

/// Executes `shadcn-dioxus update`.
pub fn run(args: UpdateArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let config = load_config(&cwd)?;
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

    let existing_css = if paths.tailwind_css.exists() {
        fs::read_to_string(&paths.tailwind_css).with_context(|| {
            format!("failed to read CSS file {}", paths.tailwind_css.display())
        })?
    } else {
        String::new()
    };
    let transform_ctx = TransformContext::new(config.clone(), existing_css);

    let mut client =
        RegistryClient::new(&cwd, config.clone(), args.registry.clone(), args.proxy.clone());

    let targets = discover_update_targets(&cwd, &config, &mut client, &args)?;
    if targets.is_empty() {
        if !args.silent {
            println!("No installed components found to update.");
        }
        return Ok(());
    }

    let tree = resolve_registry_tree(&mut client, &targets)?;
    let mut checked: Vec<CheckedItem> = Vec::with_capacity(tree.items.len());
    for item in tree.items {
        let name = item.name.clone();
        let files = item.files.clone().unwrap_or_default();
        let plans = plan_file_updates(&cwd, &config, &files, &transform_ctx, true)?;
        let outdated = plans
            .iter()
            .any(|p| matches!(p.action, FileAction::Update | FileAction::Create));
        checked.push(CheckedItem {
            name,
            item,
            plans,
            outdated,
        });
    }

    let outdated_count = checked.iter().filter(|c| c.outdated).count();
    let up_to_date_count = checked.len() - outdated_count;

    if args.dry_run {
        if !args.silent {
            println!(
                "Dry run summary ({outdated_count} outdated, {up_to_date_count} up to date; no files written):"
            );
            for entry in &checked {
                if !entry.outdated {
                    println!("  [up-to-date] {}", entry.name);
                    continue;
                }
                println!("  [outdated]   {}", entry.name);
                for plan in &entry.plans {
                    let label = match plan.action {
                        FileAction::Create => "create",
                        FileAction::Update => "update",
                        FileAction::SkipIdentical => "skip (identical)",
                        FileAction::SkipExists => "skip (exists)",
                    };
                    println!("    [{label}] {}", plan.relative_display);
                }
            }
        }
        return Ok(());
    }

    if outdated_count == 0 {
        if !args.silent {
            println!("All {} checked component(s) are up to date.", checked.len());
        }
        return Ok(());
    }

    let mut updated_files_count = 0usize;
    let mut created_files_count = 0usize;
    let mut mod_updates_count = 0usize;
    let mut outdated_items: Vec<RegistryItem> = Vec::with_capacity(outdated_count);

    for entry in checked {
        if !entry.outdated {
            continue;
        }
        let report = apply_file_updates(&entry.plans, false)?;
        created_files_count += report.created.len();
        updated_files_count += report.updated.len();

        for plan in &entry.plans {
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

        outdated_items.push(entry.item);
    }

    let merged = merge_registry_items(&outdated_items);
    let effective_deps = filter_icon_pack_dependencies(
        config.icon_library.as_deref(),
        &outdated_items,
        &merged.dependencies,
    );
    let effective_cargo_deps = filter_icon_pack_cargo_dependencies(
        config.icon_library.as_deref(),
        &outdated_items,
        &merged.cargo_dependencies,
    );

    let cargo_path = cwd.join("Cargo.toml");
    let cargo_report = if cargo_path.exists()
        && (!effective_deps.is_empty()
            || !merged.dev_dependencies.is_empty()
            || !effective_cargo_deps.is_empty())
    {
        Some(update_cargo_dependencies_with_cargo(
            &cargo_path,
            &effective_deps,
            &merged.dev_dependencies,
            &effective_cargo_deps,
            args.no_deps_install,
            false,
        )?)
    } else {
        None
    };

    let has_css_changes = merged.css_vars.light.as_ref().is_some_and(|m| !m.is_empty())
        || merged.css_vars.dark.as_ref().is_some_and(|m| !m.is_empty())
        || merged.css_vars.theme.as_ref().is_some_and(|m| !m.is_empty())
        || !merged.css.is_empty()
        || !merged.fonts.is_empty();

    let mut css_written = false;
    let mut fonts_written = false;
    if has_css_changes {
        let overwrite_css_vars = outdated_items.iter().any(|item| {
            matches!(
                item.item_type,
                RegistryItemType::RegistryTheme
                    | RegistryItemType::RegistryStyle
                    | RegistryItemType::RegistryBase
            )
        });
        let css_report = update_css_file(
            &paths.tailwind_css,
            &merged.css_vars,
            &merged.css,
            overwrite_css_vars,
            false,
        )?;
        css_written = css_report.written;

        if !merged.fonts.is_empty() {
            let font_report =
                update_fonts_from_items(&paths.tailwind_css, &merged.fonts, false)?;
            fonts_written = font_report.written;
        }
    }

    let env_report = if !merged.env_vars.is_empty() {
        let env_path = resolve_env_file_path(&cwd);
        Some(update_env_vars(&env_path, &merged.env_vars, false)?)
    } else {
        None
    };

    if !args.silent {
        println!(
            "Updated {} component(s) ({created_files_count} created, {updated_files_count} updated, {up_to_date_count} already up to date).",
            outdated_items.len()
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
        if css_written {
            println!("  updated CSS {}", paths.tailwind_css.display());
        }
        if fonts_written {
            println!("  updated fonts in {}", paths.tailwind_css.display());
        }
        if let Some(report) = &env_report
            && report.written {
                println!(
                    "  updated {} ({} var(s) added)",
                    report.env_path.display(),
                    report.added.len()
                );
            }
    }

    Ok(())
}

fn discover_update_targets(
    cwd: &std::path::Path,
    config: &shadcn_dioxus_schema::ComponentsJson,
    client: &mut RegistryClient,
    args: &UpdateArgs,
) -> Result<Vec<String>> {
    let mut targets: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    if args.items.is_empty() || args.all {
        let catalog = client.fetch_catalog(None)?;
        for catalog_item in catalog {
            let Some(candidate_files) = &catalog_item.files else {
                continue;
            };
            if candidate_files.is_empty() {
                continue;
            }
            let any_installed = candidate_files.iter().any(|file| {
                resolve_item_file_target(cwd, config, file)
                    .map(|target| target.exists())
                    .unwrap_or(false)
            });
            if any_installed && seen.insert(catalog_item.name.clone()) {
                targets.push(catalog_item.name);
            }
        }
    }

    for item in &args.items {
        let trimmed = item.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
            targets.push(trimmed.to_string());
        }
    }

    Ok(targets)
}
