use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::json;
use shadcn_dioxus_schema::urls::{
    DEFAULT_REGISTRY_STYLE_TEMPLATE, REGISTRY_ITEM_SCHEMA_URL, REGISTRY_SCHEMA_URL,
};
use shadcn_dioxus_schema::{
    CargoDependency, Registry, RegistryItem, components_json_schema, registry_item_json_schema,
    registry_json_schema, resolve_topological_order,
};

use crate::{dep_extractor, style_compiler, themes_colors};

/// Configuration for building the static registry artifacts.
#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub registry_dir: PathBuf,
    pub output_dir: PathBuf,
    pub styles: Vec<String>,
}

/// Summary of emitted registry artifacts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildSummary {
    pub styles_built: usize,
    pub items_per_style: usize,
    pub base_colors_written: usize,
    pub themes_written: usize,
}

/// Builds the complete static registry output tree under `options.output_dir` and
/// JSON Schema files under `<output_dir>/../schema/`.
pub fn build_registry(options: &BuildOptions) -> Result<BuildSummary> {
    if options.styles.is_empty() {
        bail!("at least one style must be requested");
    }

    // Validate all requested styles against the canonical 8-style list.
    for style in &options.styles {
        if !style_compiler::STYLES.iter().any(|(name, _)| *name == style) {
            let known: Vec<&str> = style_compiler::STYLES.iter().map(|(n, _)| *n).collect();
            bail!(
                "unknown style '{style}'; expected one of: {}",
                known.join(", ")
            );
        }
    }

    let manifest_path = options.registry_dir.join("registry.json");
    let manifest_raw = fs::read_to_string(&manifest_path)
        .with_context(|| format!("failed to read {}", manifest_path.display()))?;
    let registry: Registry = serde_json::from_str(&manifest_raw)
        .with_context(|| format!("failed to parse {}", manifest_path.display()))?;

    validate_catalog(&registry)?;

    let crate_deps =
        dep_extractor::load_registry_crate_deps(&options.registry_dir.join("Cargo.toml"))?;

    // Sort catalog items deterministically by name.
    let mut catalog_items = registry.items.clone();
    catalog_items.sort_by(|a, b| a.name.cmp(&b.name));

    let styles_dir = options.registry_dir.join("styles");
    let mut canonical_index_items: Option<Vec<RegistryItem>> = None;

    for style_name in &options.styles {
        let style_map = style_compiler::load_style_map(&styles_dir, style_name)
            .with_context(|| format!("failed to load style map for '{style_name}'"))?;

        let style_out_dir = options.output_dir.join("styles").join(style_name);
        fs::create_dir_all(&style_out_dir)
            .with_context(|| format!("failed to create {}", style_out_dir.display()))?;

        let mut stripped_items = Vec::with_capacity(catalog_items.len());

        for raw_item in &catalog_items {
            let compiled = compile_item(raw_item, &options.registry_dir, &crate_deps, &style_map)
                .with_context(|| {
                    format!(
                        "failed to compile item '{}' for style '{style_name}'",
                        raw_item.name
                    )
                })?;

            let item_path = style_out_dir.join(format!("{}.json", compiled.name));
            write_json_pretty(&item_path, &compiled)?;

            stripped_items.push(strip_item_content(&compiled));
        }

        // Re-check topological ordering after extracted registry dependencies are merged.
        let merged_topo = resolve_topological_order(stripped_items.clone());
        if !merged_topo.cyclic_items.is_empty() {
            bail!(
                "cyclic registry dependencies detected in style '{style_name}': {}",
                merged_topo.cyclic_items.join(", ")
            );
        }

        let style_registry = Registry {
            schema: Some(REGISTRY_SCHEMA_URL.to_string()),
            name: registry.name.clone(),
            homepage: registry.homepage.clone(),
            include: registry.include.clone(),
            items: stripped_items.clone(),
            pagination: registry.pagination.clone(),
        };
        write_json_pretty(&style_out_dir.join("registry.json"), &style_registry)?;

        if canonical_index_items.is_none() {
            canonical_index_items = Some(stripped_items);
        }
    }

    // Write `<output_dir>/index.json` (sorted Vec<RegistryItem> without files[].content).
    let index_items = canonical_index_items.unwrap_or_default();
    write_json_pretty(&options.output_dir.join("index.json"), &index_items)?;

    // Write `<output_dir>/styles/index.json`.
    let styles_index: Vec<_> = style_compiler::STYLES
        .iter()
        .map(|(name, label)| json!({ "name": name, "label": label }))
        .collect();
    write_json_pretty(
        &options.output_dir.join("styles").join("index.json"),
        &styles_index,
    )?;

    // Write `<output_dir>/colors/index.json` and `<output_dir>/colors/<baseColor>.json`.
    let colors_dir = options.output_dir.join("colors");
    write_json_pretty(
        &colors_dir.join("index.json"),
        &themes_colors::colors_index_json(),
    )?;
    let base_colors = themes_colors::base_colors();
    for base in &base_colors {
        let payload = themes_colors::base_color_json(base.name)
            .with_context(|| format!("missing base color dataset for '{}'", base.name))?;
        write_json_pretty(&colors_dir.join(format!("{}.json", base.name)), &payload)?;
    }

    // Write `<output_dir>/themes/<name>.json`.
    let themes_dir = options.output_dir.join("themes");
    let themes = themes_colors::all_themes();
    for theme in themes {
        let payload = themes_colors::theme_json(theme.name)
            .with_context(|| format!("missing theme dataset for '{}'", theme.name))?;
        write_json_pretty(&themes_dir.join(format!("{}.json", theme.name)), &payload)?;
    }

    // Write `<output_dir>/registries.json`.
    let registries_payload = json!({
        "@shadcn": DEFAULT_REGISTRY_STYLE_TEMPLATE
    });
    write_json_pretty(&options.output_dir.join("registries.json"), &registries_payload)?;

    // Write `<output_dir>/../schema/{components,registry,registry-item}.json`.
    let schema_dir = resolve_schema_dir(&options.output_dir);
    write_json_pretty(&schema_dir.join("components.json"), &components_json_schema())?;
    write_json_pretty(&schema_dir.join("registry.json"), &registry_json_schema())?;
    write_json_pretty(
        &schema_dir.join("registry-item.json"),
        &registry_item_json_schema(),
    )?;

    Ok(BuildSummary {
        styles_built: options.styles.len(),
        items_per_style: catalog_items.len(),
        base_colors_written: base_colors.len(),
        themes_written: themes.len(),
    })
}

fn validate_catalog(registry: &Registry) -> Result<()> {
    registry
        .validate()
        .context("registry catalog schema validation failed")?;

    let mut seen = BTreeSet::new();
    for item in &registry.items {
        if !seen.insert(item.name.as_str()) {
            bail!("duplicate registry item name '{}' in registry.json", item.name);
        }
    }

    let topo = resolve_topological_order(registry.items.clone());
    if !topo.cyclic_items.is_empty() {
        bail!(
            "cyclic registry dependencies detected in registry.json: {}",
            topo.cyclic_items.join(", ")
        );
    }

    Ok(())
}

fn compile_item(
    raw_item: &RegistryItem,
    registry_dir: &Path,
    crate_deps: &dep_extractor::RegistryCrateDeps,
    style_map: &style_compiler::StyleMap,
) -> Result<RegistryItem> {
    let mut item = raw_item.clone();
    item.schema = Some(REGISTRY_ITEM_SCHEMA_URL.to_string());

    let mut merged_deps: BTreeSet<String> = item
        .dependencies
        .take()
        .unwrap_or_default()
        .into_iter()
        .collect();
    let mut merged_cargo_deps: BTreeMap<(String, Option<String>), CargoDependency> = BTreeMap::new();
    for existing in item.cargo_dependencies.take().unwrap_or_default() {
        let key = (existing.name.clone(), existing.target.clone());
        merged_cargo_deps
            .entry(key)
            .and_modify(|cur| dep_extractor::merge_cargo_dep(cur, &existing))
            .or_insert(existing);
    }
    let mut merged_reg_deps: BTreeSet<String> = item
        .registry_dependencies
        .take()
        .unwrap_or_default()
        .into_iter()
        .collect();

    if let Some(files) = &mut item.files {
        for file in files.iter_mut() {
            let source_path = registry_dir.join(&file.path);
            let raw_content = fs::read_to_string(&source_path)
                .with_context(|| format!("failed to read item file {}", source_path.display()))?;

            if file.path.ends_with(".rs") {
                let stripped = registry_compiler::strip_cfg_test_items(&raw_content)
                    .with_context(|| {
                        format!("failed to strip #[cfg(test)] items in {}", source_path.display())
                    })?;

                let extracted = dep_extractor::extract_and_rewrite_rust_source(
                    &stripped,
                    &item.name,
                    crate_deps,
                )
                .with_context(|| {
                    format!("failed to extract/rewrite imports in {}", source_path.display())
                })?;

                let expanded =
                    style_compiler::expand_rust_source(&extracted.rewritten_source, style_map)
                        .with_context(|| {
                            format!(
                                "failed to expand .cn-* tokens in {} for style '{}'",
                                source_path.display(),
                                style_map.name
                            )
                        })?;

                style_compiler::verify_no_leaked_cn_tokens(&expanded).with_context(|| {
                    format!(
                        "leaked .cn-* token detected in {} for style '{}'",
                        source_path.display(),
                        style_map.name
                    )
                })?;

                merged_deps.extend(extracted.crate_dependencies);
                for cargo_dep in extracted.cargo_dependencies {
                    let key = (cargo_dep.name.clone(), cargo_dep.target.clone());
                    merged_cargo_deps
                        .entry(key)
                        .and_modify(|cur| dep_extractor::merge_cargo_dep(cur, &cargo_dep))
                        .or_insert(cargo_dep);
                }
                merged_reg_deps.extend(extracted.registry_dependencies);
                file.content = Some(expanded);
            } else {
                file.content = Some(raw_content);
            }
        }
    }

    merged_reg_deps.remove(&item.name);

    item.dependencies = if merged_deps.is_empty() {
        None
    } else {
        Some(merged_deps.into_iter().collect())
    };
    item.cargo_dependencies = if merged_cargo_deps.is_empty() {
        None
    } else {
        Some(merged_cargo_deps.into_values().collect())
    };
    item.registry_dependencies = if merged_reg_deps.is_empty() {
        None
    } else {
        Some(merged_reg_deps.into_iter().collect())
    };

    item.validate()
        .with_context(|| format!("compiled item '{}' failed schema validation", item.name))?;

    Ok(item)
}

fn strip_item_content(item: &RegistryItem) -> RegistryItem {
    let mut stripped = item.clone();
    stripped.schema = None;
    if let Some(files) = &mut stripped.files {
        for file in files.iter_mut() {
            file.content = None;
        }
    }
    stripped
}

fn resolve_schema_dir(output_dir: &Path) -> PathBuf {
    match output_dir.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join("schema"),
        _ => PathBuf::from("schema"),
    }
}

fn write_json_pretty<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory {}", parent.display()))?;
    }
    let mut json = serde_json::to_string_pretty(value)
        .with_context(|| format!("failed to serialize JSON for {}", path.display()))?;
    json.push('\n');
    fs::write(path, json).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use shadcn_dioxus_schema::RegistryItemType;

    use super::*;

    #[test]
    fn rejects_cyclic_catalog_dependencies() {
        let mut a = RegistryItem::new("alpha", RegistryItemType::RegistryUi);
        a.registry_dependencies = Some(vec!["beta".to_string()]);
        let mut b = RegistryItem::new("beta", RegistryItemType::RegistryUi);
        b.registry_dependencies = Some(vec!["alpha".to_string()]);

        let registry = Registry {
            schema: None,
            name: "test".to_string(),
            homepage: "https://example.com".to_string(),
            include: None,
            items: vec![a, b],
            pagination: None,
        };

        let err = validate_catalog(&registry).expect_err("cycle must fail closed");
        let msg = err.to_string();
        assert!(msg.contains("cyclic"), "unexpected error: {msg}");
    }

    #[test]
    fn builds_real_registry_catalog_across_all_eight_styles() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root");
        let registry_dir = workspace_root.join("crates/registry");
        let temp_root = std::env::temp_dir().join("shadcn-dioxus-xtask-builder-test");
        let output_dir = temp_root.join("r");

        if temp_root.exists() {
            fs::remove_dir_all(&temp_root).expect("clean prior test dir");
        }

        let styles: Vec<String> = style_compiler::STYLES
            .iter()
            .map(|(name, _)| (*name).to_string())
            .collect();

        let summary = build_registry(&BuildOptions {
            registry_dir,
            output_dir: output_dir.clone(),
            styles: styles.clone(),
        })
        .expect("build_registry succeeds");

        assert_eq!(summary.styles_built, 8);
        assert!(summary.items_per_style >= 3);
        assert_eq!(summary.base_colors_written, 7);
        assert_eq!(summary.themes_written, 24);

        // Verify top-level index.json
        let index_raw = fs::read_to_string(output_dir.join("index.json")).expect("read index.json");
        let index_items: Vec<RegistryItem> =
            serde_json::from_str(&index_raw).expect("parse index.json");
        assert_eq!(index_items.len(), summary.items_per_style);
        for item in &index_items {
            if let Some(files) = &item.files {
                for f in files {
                    assert!(
                        f.content.is_none(),
                        "index.json must omit file content for {}",
                        item.name
                    );
                }
            }
        }

        let expected_web_sys_features = vec![
            "Document".to_string(),
            "Event".to_string(),
            "EventTarget".to_string(),
            "HtmlDocument".to_string(),
            "KeyboardEvent".to_string(),
            "MediaQueryList".to_string(),
            "Window".to_string(),
        ];

        // Verify every style's registry.json and individual <item>.json files
        for style in &styles {
            let style_dir = output_dir.join("styles").join(style);
            let reg_raw =
                fs::read_to_string(style_dir.join("registry.json")).expect("read style registry");
            let reg: Registry = serde_json::from_str(&reg_raw).expect("parse style registry");
            assert_eq!(reg.schema.as_deref(), Some(REGISTRY_SCHEMA_URL));
            assert_eq!(reg.items.len(), summary.items_per_style);

            for meta_item in &reg.items {
                let item_raw =
                    fs::read_to_string(style_dir.join(format!("{}.json", meta_item.name)))
                        .expect("read compiled item json");
                let compiled: RegistryItem =
                    serde_json::from_str(&item_raw).expect("deserialize RegistryItem");
                assert_eq!(compiled.schema.as_deref(), Some(REGISTRY_ITEM_SCHEMA_URL));
                let files = compiled.files.as_deref().unwrap_or(&[]);
                assert!(!files.is_empty(), "expected files for {}", compiled.name);
                for f in files {
                    let content = f
                        .content
                        .as_deref()
                        .expect("compiled item file must have content");
                    if f.path.ends_with(".rs") {
                        style_compiler::verify_no_leaked_cn_tokens(content)
                            .expect("no leaked cn-* tokens");
                        assert!(
                            !content.contains("#[cfg(test)]"),
                            "emitted {}.json ({style}) must strip #[cfg(test)] blocks",
                            compiled.name
                        );
                    }
                }

                // Item-specific S2 invariants (checked on every style)
                match compiled.name.as_str() {
                    "utils" => {
                        let content = files[0].content.as_deref().unwrap();
                        assert!(
                            content.contains("twm-marker-shield-"),
                            "utils.json must preserve twm-marker-shield-"
                        );
                        assert!(
                            !content.contains("cn-marker-shield-"),
                            "utils.json must not contain cn-marker-shield-"
                        );
                    }
                    "icons" => {
                        let content = files[0].content.as_deref().unwrap();
                        assert!(
                            content.contains(r#"t == "cn-rtl-flip""#),
                            "icons.json must preserve t == \"cn-rtl-flip\" comparison verbatim"
                        );
                    }
                    "toast" => {
                        let reg_deps = compiled.registry_dependencies.as_deref().unwrap_or(&[]);
                        for forbidden in [
                            "date-field",
                            "date-range-field",
                            "slider",
                            "sonner",
                            "time-field",
                            "time-range-field",
                        ] {
                            assert!(
                                !reg_deps.iter().any(|d| d == forbidden),
                                "toast.json ({style}) leaked `{forbidden}` into registryDependencies: {reg_deps:?}"
                            );
                        }
                    }
                    "sidebar" | "use-mobile" => {
                        let cargo_deps = compiled
                            .cargo_dependencies
                            .as_deref()
                            .unwrap_or_else(|| panic!("{}.json must emit cargoDependencies", compiled.name));
                        let web_sys = cargo_deps
                            .iter()
                            .find(|d| d.name == "web-sys")
                            .expect("web-sys cargoDependency");
                        assert_eq!(
                            web_sys.target.as_deref(),
                            Some("cfg(target_arch = \"wasm32\")")
                        );
                        assert_eq!(web_sys.features, expected_web_sys_features);
                        let wasm_bindgen = cargo_deps
                            .iter()
                            .find(|d| d.name == "wasm-bindgen")
                            .expect("wasm-bindgen cargoDependency");
                        assert_eq!(
                            wasm_bindgen.target.as_deref(),
                            Some("cfg(target_arch = \"wasm32\")")
                        );
                    }
                    _ => {}
                }
            }
        }

        // Verify colors, themes, registries, and schemas exist
        assert!(output_dir.join("styles/index.json").exists());
        assert!(output_dir.join("colors/index.json").exists());
        assert!(output_dir.join("colors/neutral.json").exists());
        assert!(output_dir.join("themes/amber.json").exists());

        let registries_raw =
            fs::read_to_string(output_dir.join("registries.json")).expect("read registries.json");
        let registries_val: serde_json::Value =
            serde_json::from_str(&registries_raw).expect("parse registries.json");
        assert_eq!(
            registries_val.get("@shadcn").and_then(|v| v.as_str()),
            Some(DEFAULT_REGISTRY_STYLE_TEMPLATE)
        );
        assert!(
            registries_val.get("@shadcn-dioxus").is_none(),
            "registries.json must emit @shadcn, not @shadcn-dioxus"
        );

        let schema_dir = temp_root.join("schema");
        assert!(schema_dir.join("components.json").exists());
        assert!(schema_dir.join("registry.json").exists());
        assert!(schema_dir.join("registry-item.json").exists());

        // Cleanup temporary test artifacts
        let _ = fs::remove_dir_all(&temp_root);
    }
}
