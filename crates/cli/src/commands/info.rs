use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use shadcn_dioxus_schema::ComponentsJson;
use toml_edit::{DocumentMut, Item};

use crate::cli::InfoArgs;
use crate::commands::resolve_cwd;
use crate::config::{ResolvedPaths, load_config_or_shadow};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolvedPathsInfo {
    project_root: String,
    src_root: String,
    components: String,
    ui: String,
    utils: String,
    lib: String,
    hooks: String,
    icons: String,
    tailwind_css: String,
}

impl From<&ResolvedPaths> for ResolvedPathsInfo {
    fn from(p: &ResolvedPaths) -> Self {
        Self {
            project_root: p.project_root.display().to_string(),
            src_root: p.src_root.display().to_string(),
            components: p.components.display().to_string(),
            ui: p.ui.display().to_string(),
            utils: p.utils.display().to_string(),
            lib: p.lib.display().to_string(),
            hooks: p.hooks.display().to_string(),
            icons: p.icons.display().to_string(),
            tailwind_css: p.tailwind_css.display().to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectInfo {
    cwd: String,
    package_name: Option<String>,
    dioxus_version: Option<String>,
    monoxus_version: Option<String>,
    has_components_json: bool,
    config: ComponentsJson,
    resolved_paths: ResolvedPathsInfo,
    installed_ui_modules: Vec<String>,
}

/// Executes `shadcn-dioxus info`.
pub fn run(args: InfoArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let (config, has_components_json) = load_config_or_shadow(&cwd)?;
    let paths = ResolvedPaths::from_config(&cwd, &config);

    let (package_name, dioxus_version, monoxus_version) = inspect_cargo_toml(&cwd.join("Cargo.toml"))?;
    let installed_ui_modules = scan_installed_ui_modules(&paths.ui)?;

    let info = ProjectInfo {
        cwd: cwd.display().to_string(),
        package_name,
        dioxus_version,
        monoxus_version,
        has_components_json,
        config,
        resolved_paths: ResolvedPathsInfo::from(&paths),
        installed_ui_modules,
    };

    if args.json {
        let json = serde_json::to_string_pretty(&info).context("failed to serialize project info")?;
        println!("{json}");
        return Ok(());
    }

    println!("Project Info");
    println!("  cwd:             {}", info.cwd);
    println!(
        "  package:         {}",
        info.package_name.as_deref().unwrap_or("(not found)")
    );
    println!(
        "  dioxus:          {}",
        info.dioxus_version.as_deref().unwrap_or("(not declared)")
    );
    println!(
        "  monoxus:         {}",
        info.monoxus_version.as_deref().unwrap_or("(not declared)")
    );
    println!(
        "  components.json: {}",
        if info.has_components_json {
            "found"
        } else {
            "not found (using defaults)"
        }
    );
    println!("  style:           {}", info.config.style);
    println!("  baseColor:       {}", info.config.tailwind.base_color);
    println!("  css:             {}", info.resolved_paths.tailwind_css);
    println!("  ui dir:          {}", info.resolved_paths.ui);
    println!("  utils:           {}", info.resolved_paths.utils);
    if info.installed_ui_modules.is_empty() {
        println!("  ui modules:      (none)");
    } else {
        println!("  ui modules:      {}", info.installed_ui_modules.join(", "));
    }

    Ok(())
}

fn inspect_cargo_toml(
    cargo_toml_path: &Path,
) -> Result<(Option<String>, Option<String>, Option<String>)> {
    if !cargo_toml_path.is_file() {
        return Ok((None, None, None));
    }
    let raw = fs::read_to_string(cargo_toml_path)
        .with_context(|| format!("failed to read {}", cargo_toml_path.display()))?;
    let doc: DocumentMut = raw
        .parse()
        .with_context(|| format!("failed to parse {}", cargo_toml_path.display()))?;

    let package_name = doc
        .get("package")
        .and_then(Item::as_table_like)
        .and_then(|t| t.get("name"))
        .and_then(Item::as_str)
        .map(str::to_string);

    let dioxus_version = extract_dep_version(&doc, "dioxus");
    let monoxus_version = extract_dep_version(&doc, "monoxus");

    Ok((package_name, dioxus_version, monoxus_version))
}

fn extract_dep_version(doc: &DocumentMut, dep_name: &str) -> Option<String> {
    let item = doc
        .get("dependencies")
        .and_then(Item::as_table_like)
        .and_then(|t| t.get(dep_name))?;

    if let Some(ver) = item.as_str() {
        return Some(ver.to_string());
    }
    if let Some(tbl) = item.as_table_like() {
        if let Some(ver) = tbl.get("version").and_then(Item::as_str) {
            return Some(ver.to_string());
        }
        if tbl.get("workspace").and_then(Item::as_bool) == Some(true) {
            return Some("workspace".to_string());
        }
        if let Some(path) = tbl.get("path").and_then(Item::as_str) {
            return Some(format!("path:{path}"));
        }
    }
    None
}

fn scan_installed_ui_modules(ui_dir: &Path) -> Result<Vec<String>> {
    if !ui_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut modules = Vec::new();
    for entry in fs::read_dir(ui_dir)
        .with_context(|| format!("failed to read UI directory {}", ui_dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("rs") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                if stem != "mod" {
                    modules.push(stem.to_string());
                }
            }
        }
    }
    modules.sort();
    Ok(modules)
}
