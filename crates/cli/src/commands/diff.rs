use std::fs;

use anyhow::{Context, Result};

use crate::cli::DiffArgs;
use crate::commands::resolve_cwd;
use crate::config::{ResolvedPaths, load_config, resolve_item_file_target};
use crate::fetcher::RegistryClient;
use crate::transformers::TransformContext;
use crate::updaters::{format_unified_diff, plan_file_updates};

/// Executes `shadcn-dioxus diff`.
pub fn run(args: DiffArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let config = load_config(&cwd)?;
    let paths = ResolvedPaths::from_config(&cwd, &config);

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

    if let Some(component) = &args.component {
        let (item, _) = client.fetch_item(component)?;
        let files = item.files.unwrap_or_default();
        let plans = plan_file_updates(&cwd, &config, &files, &transform_ctx, true)?;

        let mut printed_any = false;
        for plan in &plans {
            let old = plan.old_content.as_deref().unwrap_or("");
            let diff = format_unified_diff(&plan.relative_display, old, &plan.new_content);
            if !diff.is_empty() {
                print!("{diff}");
                printed_any = true;
            }
        }
        if !printed_any {
            println!("No updates found for `{component}`.");
        }
        return Ok(());
    }

    // Without a component argument, scan catalog items that have installed files on disk.
    let catalog = client.fetch_catalog(None)?;
    let mut differing: Vec<String> = Vec::new();

    for catalog_item in catalog {
        let candidate_files = match &catalog_item.files {
            Some(files) if !files.is_empty() => files.clone(),
            _ => continue,
        };

        let mut any_installed = false;
        for file in &candidate_files {
            if let Ok(target) = resolve_item_file_target(&cwd, &config, file) {
                if target.exists() {
                    any_installed = true;
                    break;
                }
            }
        }
        if !any_installed {
            continue;
        }

        // Fetch full item payload if catalog omitted file contents.
        let full_files = if candidate_files.iter().any(|f| f.content.is_none()) {
            let (full_item, _) = client.fetch_item(&catalog_item.name)?;
            full_item.files.unwrap_or_default()
        } else {
            candidate_files
        };

        let plans = plan_file_updates(&cwd, &config, &full_files, &transform_ctx, true)?;
        let has_diff = plans.iter().any(|plan| {
            plan.old_content
                .as_deref()
                .is_some_and(|old| old != plan.new_content)
        });
        if has_diff {
            differing.push(catalog_item.name);
        }
    }

    if differing.is_empty() {
        println!("No updates found.");
    } else {
        println!("The following components have updates available:");
        for name in differing {
            println!("  - {name}");
        }
        println!("\nRun `shadcn-dioxus diff <component>` to inspect changes.");
    }

    Ok(())
}
