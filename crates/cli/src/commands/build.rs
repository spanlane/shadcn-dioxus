use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use shadcn_dioxus_schema::{Registry, RegistryItem, is_safe_target};

use crate::cli::BuildArgs;
use crate::commands::resolve_cwd;

const REGISTRY_ITEM_SCHEMA_URL: &str = "https://shadcn-dioxus.com/schema/registry-item.json";

/// Executes `shadcn-dioxus build` (and `shadcn-dioxus registry build`).
pub fn run(args: BuildArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let registry_path = if args.registry.is_absolute() {
        args.registry.clone()
    } else {
        cwd.join(&args.registry)
    };
    let output_dir = if args.output.is_absolute() {
        args.output.clone()
    } else {
        cwd.join(&args.output)
    };

    let raw = fs::read_to_string(&registry_path)
        .with_context(|| format!("failed to read registry manifest {}", registry_path.display()))?;
    let registry: Registry = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse registry manifest {}", registry_path.display()))?;
    registry
        .validate()
        .with_context(|| format!("invalid registry manifest {}", registry_path.display()))?;

    let base_dir = registry_path.parent().unwrap_or(&cwd);
    let base_root_str = base_dir.to_string_lossy();
    let cwd_root_str = cwd.to_string_lossy();

    fs::create_dir_all(&output_dir)
        .with_context(|| format!("failed to create output directory {}", output_dir.display()))?;

    let mut index_items: Vec<RegistryItem> = Vec::with_capacity(registry.items.len());

    for item in &registry.items {
        item.validate()
            .with_context(|| format!("invalid registry item `{}`", item.name))?;

        let mut built = item.clone();
        if built.schema.is_none() {
            built.schema = Some(REGISTRY_ITEM_SCHEMA_URL.to_string());
        }

        if let Some(files) = &mut built.files {
            for file in files.iter_mut() {
                if !is_safe_target(&file.path, &base_root_str)
                    || !is_safe_target(&file.path, &cwd_root_str)
                {
                    bail!(
                        "unsafe file path `{}` rejected while building item `{}`",
                        file.path,
                        item.name
                    );
                }
                if let Some(target) = &file.target {
                    if !is_safe_target(target, &cwd_root_str) {
                        bail!(
                            "unsafe target path `{target}` rejected while building item `{}`",
                            item.name
                        );
                    }
                }

                if file.content.is_none() {
                    let source_path = resolve_source_file(base_dir, &cwd, &file.path);
                    let content = fs::read_to_string(&source_path).with_context(|| {
                        format!(
                            "failed to read source file `{}` for item `{}`",
                            source_path.display(),
                            item.name
                        )
                    })?;
                    file.content = Some(content);
                }
            }
        }

        let item_filename = format!("{}.json", built.name);
        if built.name.contains('/')
            || built.name.contains('\\')
            || !is_safe_target(&item_filename, &output_dir.to_string_lossy())
        {
            bail!(
                "refusing to write registry item with unsafe name `{}` outside `{}`",
                built.name,
                output_dir.display()
            );
        }
        let item_out_path = output_dir.join(&item_filename);
        let item_json = serde_json::to_string_pretty(&built)
            .with_context(|| format!("failed to serialize item `{}`", built.name))?;
        fs::write(&item_out_path, format!("{item_json}\n"))
            .with_context(|| format!("failed to write {}", item_out_path.display()))?;

        let mut index_entry = built;
        if let Some(files) = &mut index_entry.files {
            for file in files.iter_mut() {
                file.content = None;
            }
        }
        index_items.push(index_entry);
    }

    index_items.sort_by(|a, b| a.name.cmp(&b.name));

    let index_path = output_dir.join("index.json");
    let index_json =
        serde_json::to_string_pretty(&index_items).context("failed to serialize index.json")?;
    fs::write(&index_path, format!("{index_json}\n"))
        .with_context(|| format!("failed to write {}", index_path.display()))?;

    println!(
        "Built {} registry item(s) into {}",
        index_items.len(),
        output_dir.display()
    );

    Ok(())
}

fn resolve_source_file(base_dir: &std::path::Path, cwd: &std::path::Path, rel: &str) -> PathBuf {
    let from_base = base_dir.join(rel);
    if from_base.is_file() {
        from_base
    } else {
        cwd.join(rel)
    }
}
