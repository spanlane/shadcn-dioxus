use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use shadcn_dioxus_schema::CargoDependency;
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, TableLike, Value, value};

/// Summary of dependency mutations planned or applied to `Cargo.toml`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CargoUpdateReport {
    pub added_deps: Vec<(String, String)>,
    pub added_dev_deps: Vec<(String, String)>,
    pub updated_deps: Vec<String>,
    pub skipped_existing: Vec<String>,
    pub skipped_due_to_flag: Vec<String>,
    pub written: bool,
}

/// Parses a `"pkg@ver"` specification (splitting on the last `@` where lhs is non-empty).
pub fn parse_dep_spec(spec: &str) -> (String, String) {
    let trimmed = spec.trim();
    if let Some(idx) = trimmed.rfind('@') {
        let lhs = trimmed[..idx].trim();
        let rhs = trimmed[idx + 1..].trim();
        if !lhs.is_empty() && !rhs.is_empty() {
            return (lhs.to_string(), rhs.to_string());
        }
    }
    (trimmed.to_string(), "*".to_string())
}

/// Losslessly updates `[dependencies]` and `[dev-dependencies]` in `Cargo.toml` using `toml_edit`.
///
/// - Preserves comments, key ordering, and formatting.
/// - Never overwrites already-present dependency entries.
/// - Skips all writes when `no_deps_install || dry_run`.
pub fn update_cargo_dependencies(
    cargo_toml_path: &Path,
    deps: &[String],
    dev_deps: &[String],
    no_deps_install: bool,
    dry_run: bool,
) -> Result<CargoUpdateReport> {
    update_cargo_dependencies_with_cargo(
        cargo_toml_path,
        deps,
        dev_deps,
        &[],
        no_deps_install,
        dry_run,
    )
}

/// Losslessly updates `[dependencies]`, `[dev-dependencies]`, and structured `CargoDependency`
/// entries (including `[target.'cfg(...)'.dependencies]`, `features`, and `default-features = false`)
/// in `Cargo.toml` using `toml_edit`.
///
/// - Deduplicates flat `deps` against `cargo_deps` by crate name so target-qualified crates
///   are never written into unconditional `[dependencies]`.
/// - Merges missing features into existing string, inline-table (`version`/`workspace`/`path`/`git`),
///   or sub-table entries without clobbering existing user keys or features.
/// - Skips all writes when `no_deps_install || dry_run`.
pub fn update_cargo_dependencies_with_cargo(
    cargo_toml_path: &Path,
    deps: &[String],
    dev_deps: &[String],
    cargo_deps: &[CargoDependency],
    no_deps_install: bool,
    dry_run: bool,
) -> Result<CargoUpdateReport> {
    let mut report = CargoUpdateReport::default();

    if no_deps_install {
        let mut seen = HashSet::new();
        for spec in deps.iter().chain(dev_deps.iter()) {
            let (name, _) = parse_dep_spec(spec);
            if !name.is_empty() && seen.insert(name.clone()) {
                report.skipped_due_to_flag.push(name);
            }
        }
        for dep in cargo_deps {
            let name = dep.name.trim();
            if !name.is_empty() && seen.insert(name.to_string()) {
                report.skipped_due_to_flag.push(name.to_string());
            }
        }
        return Ok(report);
    }

    if deps.is_empty() && dev_deps.is_empty() && cargo_deps.is_empty() {
        return Ok(report);
    }

    let raw = fs::read_to_string(cargo_toml_path)
        .with_context(|| format!("failed to read {}", cargo_toml_path.display()))?;
    let mut doc: DocumentMut = raw
        .parse()
        .with_context(|| format!("failed to parse {}", cargo_toml_path.display()))?;

    let structured_names: HashSet<&str> = cargo_deps
        .iter()
        .map(|d| d.name.trim())
        .filter(|n| !n.is_empty())
        .collect();

    apply_dep_section(
        &mut doc,
        "dependencies",
        deps,
        &structured_names,
        &mut report.added_deps,
        &mut report.skipped_existing,
    );
    apply_cargo_dependencies(
        &mut doc,
        cargo_deps,
        &mut report.added_deps,
        &mut report.updated_deps,
        &mut report.skipped_existing,
    );
    apply_dep_section(
        &mut doc,
        "dev-dependencies",
        dev_deps,
        &HashSet::new(),
        &mut report.added_dev_deps,
        &mut report.skipped_existing,
    );

    let has_changes = !report.added_deps.is_empty()
        || !report.added_dev_deps.is_empty()
        || !report.updated_deps.is_empty();
    if has_changes && !dry_run {
        fs::write(cargo_toml_path, doc.to_string())
            .with_context(|| format!("failed to write {}", cargo_toml_path.display()))?;
        report.written = true;
    }

    Ok(report)
}

fn apply_dep_section(
    doc: &mut DocumentMut,
    section: &str,
    specs: &[String],
    skip_names: &HashSet<&str>,
    added: &mut Vec<(String, String)>,
    skipped_existing: &mut Vec<String>,
) {
    if specs.is_empty() {
        return;
    }

    let mut seen = HashSet::new();
    let mut pending = Vec::new();
    for spec in specs {
        let (name, ver) = parse_dep_spec(spec);
        if name.is_empty() || skip_names.contains(name.as_str()) || !seen.insert(name.clone()) {
            continue;
        }
        let exists = doc
            .get(section)
            .and_then(Item::as_table_like)
            .is_some_and(|tbl| tbl.contains_key(&name));
        if exists {
            skipped_existing.push(name);
        } else {
            pending.push((name, ver));
        }
    }

    if pending.is_empty() {
        return;
    }

    if !doc.contains_key(section) {
        doc.insert(section, Item::Table(Table::new()));
    }
    if let Some(table) = doc.get_mut(section).and_then(Item::as_table_like_mut) {
        for (name, ver) in pending {
            table.insert(&name, value(ver.clone()));
            added.push((name, ver));
        }
    }
}

fn apply_cargo_dependencies(
    doc: &mut DocumentMut,
    cargo_deps: &[CargoDependency],
    added: &mut Vec<(String, String)>,
    updated: &mut Vec<String>,
    skipped_existing: &mut Vec<String>,
) {
    for dep in cargo_deps {
        let name = dep.name.trim();
        if name.is_empty() {
            continue;
        }

        let target = dep
            .target
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty());
        let ver = dep.version.trim();
        let effective_ver = if ver.is_empty() { "*" } else { ver };
        let features = sorted_unique_features(&dep.features);
        let needs_no_default_features = dep.default_features == Some(false);

        let entry_exists = get_target_dep_table(doc, target)
            .is_some_and(|tbl| tbl.contains_key(name));

        if !entry_exists {
            if let Some(table) = ensure_target_dep_table_mut(doc, target) {
                let item = build_new_cargo_dep_item(
                    effective_ver,
                    &features,
                    needs_no_default_features,
                );
                table.insert(name, item);
                added.push((name.to_string(), effective_ver.to_string()));
            }
            continue;
        }

        let Some(table) = get_target_dep_table_mut(doc, target) else {
            continue;
        };
        let Some(existing_item) = table.get_mut(name) else {
            continue;
        };

        let mutated = merge_into_existing_dep_item(
            existing_item,
            &features,
            needs_no_default_features,
        );
        if mutated {
            updated.push(name.to_string());
        } else {
            skipped_existing.push(name.to_string());
        }
    }
}

fn sorted_unique_features(raw: &[String]) -> Vec<String> {
    raw.iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn build_features_array(features: &[String]) -> Array {
    let mut arr = Array::new();
    for feat in features {
        arr.push(feat.as_str());
    }
    arr
}

fn build_new_cargo_dep_item(
    ver: &str,
    features: &[String],
    no_default_features: bool,
) -> Item {
    if features.is_empty() && !no_default_features {
        return value(ver);
    }

    let mut inline = InlineTable::new();
    inline.insert("version", Value::from(ver));
    if no_default_features {
        inline.insert("default-features", Value::from(false));
    }
    if !features.is_empty() {
        inline.insert("features", Value::Array(build_features_array(features)));
    }
    inline.fmt();
    Item::Value(Value::InlineTable(inline))
}

fn merge_into_existing_dep_item(
    item: &mut Item,
    wanted_features: &[String],
    no_default_features: bool,
) -> bool {
    match item {
        Item::Value(Value::String(existing_str)) => {
            if wanted_features.is_empty() && !no_default_features {
                return false;
            }
            let existing_ver = existing_str.value().clone();
            *item = build_new_cargo_dep_item(
                &existing_ver,
                wanted_features,
                no_default_features,
            );
            true
        }
        Item::Value(Value::InlineTable(inline)) => {
            if wanted_features.is_empty() {
                return false;
            }
            let changed = match inline.get_mut("features") {
                Some(Value::Array(arr)) => merge_missing_features(arr, wanted_features),
                Some(_) => false,
                None => {
                    inline.insert(
                        "features",
                        Value::Array(build_features_array(wanted_features)),
                    );
                    true
                }
            };
            if changed {
                inline.fmt();
            }
            changed
        }
        Item::Table(sub_table) => {
            if wanted_features.is_empty() {
                return false;
            }
            match sub_table.get_mut("features") {
                Some(Item::Value(Value::Array(arr))) => {
                    merge_missing_features(arr, wanted_features)
                }
                Some(_) => false,
                None => {
                    sub_table.insert(
                        "features",
                        Item::Value(Value::Array(build_features_array(wanted_features))),
                    );
                    true
                }
            }
        }
        _ => false,
    }
}

fn merge_missing_features(arr: &mut Array, wanted_features: &[String]) -> bool {
    let existing: HashSet<String> = arr
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    let mut changed = false;
    for feat in wanted_features {
        if !existing.contains(feat.as_str()) {
            arr.push(feat.as_str());
            changed = true;
        }
    }
    changed
}

fn get_target_dep_table<'a>(doc: &'a DocumentMut, target: Option<&str>) -> Option<&'a dyn TableLike> {
    match target {
        None => doc.get("dependencies").and_then(Item::as_table_like),
        Some(cfg) => doc
            .get("target")
            .and_then(Item::as_table_like)
            .and_then(|t| t.get(cfg))
            .and_then(Item::as_table_like)
            .and_then(|c| c.get("dependencies"))
            .and_then(Item::as_table_like),
    }
}

fn get_target_dep_table_mut<'a>(
    doc: &'a mut DocumentMut,
    target: Option<&str>,
) -> Option<&'a mut dyn TableLike> {
    match target {
        None => doc.get_mut("dependencies").and_then(Item::as_table_like_mut),
        Some(cfg) => doc
            .get_mut("target")
            .and_then(Item::as_table_like_mut)
            .and_then(|t| t.get_mut(cfg))
            .and_then(Item::as_table_like_mut)
            .and_then(|c| c.get_mut("dependencies"))
            .and_then(Item::as_table_like_mut),
    }
}

fn ensure_target_dep_table_mut<'a>(
    doc: &'a mut DocumentMut,
    target: Option<&str>,
) -> Option<&'a mut dyn TableLike> {
    match target {
        None => {
            if !doc.contains_key("dependencies") {
                doc.insert("dependencies", Item::Table(Table::new()));
            }
            doc.get_mut("dependencies").and_then(Item::as_table_like_mut)
        }
        Some(cfg) => {
            if !doc.contains_key("target") {
                let mut target_tbl = Table::new();
                target_tbl.set_implicit(true);
                doc.insert("target", Item::Table(target_tbl));
            }
            let target_tbl = doc.get_mut("target").and_then(Item::as_table_like_mut)?;
            if !target_tbl.contains_key(cfg) {
                let mut cfg_tbl = Table::new();
                cfg_tbl.set_implicit(true);
                target_tbl.insert(cfg, Item::Table(cfg_tbl));
            }
            let cfg_tbl = target_tbl.get_mut(cfg).and_then(Item::as_table_like_mut)?;
            if !cfg_tbl.contains_key("dependencies") {
                cfg_tbl.insert("dependencies", Item::Table(Table::new()));
            }
            cfg_tbl
                .get_mut("dependencies")
                .and_then(Item::as_table_like_mut)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn preserves_comments_skips_existing_and_honors_flags() {
        let dir = TempDir::new().unwrap();
        let cargo_path = dir.path().join("Cargo.toml");
        let initial = r#"[package]
name = "demo"
version = "0.1.0"
edition = "2024"

[dependencies]
# Keep this comment intact
dioxus = "0.8.0-alpha.4"
monoxus = { version = "0.4.2", features = ["native"] }
"#;
        fs::write(&cargo_path, initial).unwrap();

        // no_deps_install does not touch disk
        let skipped_report = update_cargo_dependencies(
            &cargo_path,
            &["tw_merge@0.1".to_string(), "monoxus@0.4.2".to_string()],
            &[],
            true,
            false,
        )
        .unwrap();
        assert!(!skipped_report.written);
        assert_eq!(skipped_report.skipped_due_to_flag, vec!["tw_merge", "monoxus"]);
        assert_eq!(fs::read_to_string(&cargo_path).unwrap(), initial);

        // dry_run reports planned additions without writing
        let dry_report = update_cargo_dependencies(
            &cargo_path,
            &["tw_merge@0.1".to_string(), "monoxus@0.4.2".to_string()],
            &["tempfile@3".to_string()],
            false,
            true,
        )
        .unwrap();
        assert!(!dry_report.written);
        assert_eq!(dry_report.added_deps, vec![("tw_merge".to_string(), "0.1".to_string())]);
        assert_eq!(dry_report.added_dev_deps, vec![("tempfile".to_string(), "3".to_string())]);
        assert_eq!(dry_report.skipped_existing, vec!["monoxus"]);
        assert_eq!(fs::read_to_string(&cargo_path).unwrap(), initial);

        // Real write preserves comments and existing table entry
        let real_report = update_cargo_dependencies(
            &cargo_path,
            &["tw_merge@0.1".to_string(), "monoxus@0.4.2".to_string()],
            &["tempfile@3".to_string()],
            false,
            false,
        )
        .unwrap();
        assert!(real_report.written);

        let updated = fs::read_to_string(&cargo_path).unwrap();
        assert!(updated.contains("# Keep this comment intact"));
        assert!(updated.contains(r#"monoxus = { version = "0.4.2", features = ["native"] }"#));
        assert!(updated.contains(r#"tw_merge = "0.1""#));
        assert!(updated.contains(r#"tempfile = "3""#));

        // Second run is idempotent
        let rerun = update_cargo_dependencies(
            &cargo_path,
            &["tw_merge@0.1".to_string()],
            &["tempfile@3".to_string()],
            false,
            false,
        )
        .unwrap();
        assert!(!rerun.written);
        assert!(rerun.added_deps.is_empty());
        assert_eq!(rerun.skipped_existing, vec!["tw_merge", "tempfile"]);
    }

    #[test]
    fn writes_target_cfg_wasm32_inline_tables_and_deduplicates_flat_deps() {
        let dir = TempDir::new().unwrap();
        let cargo_path = dir.path().join("Cargo.toml");
        let initial = r#"[package]
name = "demo"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = "0.8.0-alpha.4"
"#;
        fs::write(&cargo_path, initial).unwrap();

        let wasm_cfg = r#"cfg(target_arch = "wasm32")"#;
        let flat_deps = vec![
            "monoxus@0.4.2".to_string(),
            "web-sys@0.3".to_string(),
            "wasm-bindgen@0.2".to_string(),
        ];
        let cargo_deps = vec![
            CargoDependency {
                name: "web-sys".to_string(),
                version: "0.3".to_string(),
                features: vec!["Window".to_string(), "MediaQueryList".to_string()],
                default_features: Some(false),
                target: Some(wasm_cfg.to_string()),
            },
            CargoDependency {
                name: "wasm-bindgen".to_string(),
                version: "0.2".to_string(),
                features: vec![],
                default_features: None,
                target: Some(wasm_cfg.to_string()),
            },
        ];

        let report = update_cargo_dependencies_with_cargo(
            &cargo_path,
            &flat_deps,
            &[],
            &cargo_deps,
            false,
            false,
        )
        .unwrap();
        assert!(report.written);

        let updated = fs::read_to_string(&cargo_path).unwrap();
        let parsed: DocumentMut = updated.parse().expect("emitted Cargo.toml must be valid TOML");

        // Flat deps must NOT contain target-qualified web-sys or wasm-bindgen
        let root_deps = parsed["dependencies"].as_table().unwrap();
        assert_eq!(root_deps.get("monoxus").and_then(Item::as_str), Some("0.4.2"));
        assert!(!root_deps.contains_key("web-sys"), "web-sys leaked into [dependencies]:\n{updated}");
        assert!(
            !root_deps.contains_key("wasm-bindgen"),
            "wasm-bindgen leaked into [dependencies]:\n{updated}"
        );

        // Target table must be valid Cargo TOML with proper features & default-features
        assert!(
            updated.contains(r#"[target.'cfg(target_arch = "wasm32")'.dependencies]"#),
            "expected valid target header in:\n{updated}"
        );
        let wasm_deps = parsed["target"][wasm_cfg]["dependencies"]
            .as_table()
            .expect("wasm32 target dependencies table");
        assert_eq!(wasm_deps.get("wasm-bindgen").and_then(Item::as_str), Some("0.2"));
        let web_sys = wasm_deps["web-sys"].as_inline_table().expect("web-sys inline table");
        assert_eq!(web_sys.get("version").and_then(Value::as_str), Some("0.3"));
        assert_eq!(
            web_sys.get("default-features").and_then(Value::as_bool),
            Some(false)
        );
        let feats: Vec<&str> = web_sys["features"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(feats, vec!["MediaQueryList", "Window"]);

        // Re-running is idempotent
        let rerun = update_cargo_dependencies_with_cargo(
            &cargo_path,
            &flat_deps,
            &[],
            &cargo_deps,
            false,
            false,
        )
        .unwrap();
        assert!(!rerun.written);
        assert!(rerun.added_deps.is_empty());
        assert!(rerun.updated_deps.is_empty());
    }

    #[test]
    fn merges_missing_features_into_string_inline_table_workspace_and_subtable_entries() {
        let dir = TempDir::new().unwrap();
        let cargo_path = dir.path().join("Cargo.toml");
        let wasm_cfg = r#"cfg(target_arch = "wasm32")"#;
        let initial = r#"[package]
name = "demo"
version = "0.1.0"
edition = "2024"

[dependencies]
str-dep = "0.3"
inline-dep = { version = "1.0", features = ["existing_feat"] }
ws-dep = { workspace = true }
path-dep = { path = "../local-crate", optional = true }

[dependencies.sub-dep]
version = "2.0"
features = ["alpha"]

[target.'cfg(target_arch = "wasm32")'.dependencies]
web-sys = { version = "0.3", features = ["Window", "UserCustom"] }
"#;
        fs::write(&cargo_path, initial).unwrap();

        let cargo_deps = vec![
            CargoDependency {
                name: "str-dep".to_string(),
                version: "0.9".to_string(), // existing "0.3" must be preserved
                features: vec!["feat_a".to_string()],
                default_features: Some(false),
                target: None,
            },
            CargoDependency {
                name: "inline-dep".to_string(),
                version: "1.0".to_string(),
                features: vec!["existing_feat".to_string(), "added_feat".to_string()],
                default_features: None,
                target: None,
            },
            CargoDependency {
                name: "ws-dep".to_string(),
                version: "1.0".to_string(),
                features: vec!["derive".to_string()],
                default_features: None,
                target: None,
            },
            CargoDependency {
                name: "path-dep".to_string(),
                version: "0.1".to_string(),
                features: vec!["extra".to_string()],
                default_features: None,
                target: None,
            },
            CargoDependency {
                name: "sub-dep".to_string(),
                version: "2.0".to_string(),
                features: vec!["alpha".to_string(), "beta".to_string()],
                default_features: None,
                target: None,
            },
            CargoDependency {
                name: "web-sys".to_string(),
                version: "0.3".to_string(),
                features: vec!["MediaQueryList".to_string(), "Window".to_string()],
                default_features: None,
                target: Some(wasm_cfg.to_string()),
            },
        ];

        let report = update_cargo_dependencies_with_cargo(
            &cargo_path,
            &[],
            &[],
            &cargo_deps,
            false,
            false,
        )
        .unwrap();
        assert!(report.written);
        assert_eq!(report.updated_deps.len(), 6);

        let updated = fs::read_to_string(&cargo_path).unwrap();
        let parsed: DocumentMut = updated.parse().expect("merged Cargo.toml must be valid TOML");
        let deps = parsed["dependencies"].as_table().unwrap();

        // String -> inline table preserving existing "0.3"
        let str_dep = deps["str-dep"].as_inline_table().unwrap();
        assert_eq!(str_dep.get("version").and_then(Value::as_str), Some("0.3"));
        assert_eq!(str_dep.get("default-features").and_then(Value::as_bool), Some(false));
        assert_eq!(
            str_dep["features"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<Vec<_>>(),
            vec!["feat_a"]
        );

        // Inline table -> preserves existing_feat and appends added_feat
        let inline_dep = deps["inline-dep"].as_inline_table().unwrap();
        assert_eq!(inline_dep.get("version").and_then(Value::as_str), Some("1.0"));
        assert_eq!(
            inline_dep["features"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<Vec<_>>(),
            vec!["existing_feat", "added_feat"]
        );

        // Workspace table -> preserves workspace = true and adds features
        let ws_dep = deps["ws-dep"].as_inline_table().unwrap();
        assert_eq!(ws_dep.get("workspace").and_then(Value::as_bool), Some(true));
        assert!(ws_dep.get("version").is_none());
        assert_eq!(
            ws_dep["features"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<Vec<_>>(),
            vec!["derive"]
        );

        // Path table -> preserves path & optional and adds features
        let path_dep = deps["path-dep"].as_inline_table().unwrap();
        assert_eq!(path_dep.get("path").and_then(Value::as_str), Some("../local-crate"));
        assert_eq!(path_dep.get("optional").and_then(Value::as_bool), Some(true));
        assert_eq!(
            path_dep["features"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<Vec<_>>(),
            vec!["extra"]
        );

        // Sub-table -> preserves version & alpha, appends beta
        let sub_dep = deps["sub-dep"].as_table().unwrap();
        assert_eq!(sub_dep.get("version").and_then(Item::as_str), Some("2.0"));
        assert_eq!(
            sub_dep["features"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<Vec<_>>(),
            vec!["alpha", "beta"]
        );

        // Target table web-sys -> preserves UserCustom & Window, appends MediaQueryList
        let web_sys = parsed["target"][wasm_cfg]["dependencies"]["web-sys"]
            .as_inline_table()
            .unwrap();
        assert_eq!(
            web_sys["features"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<Vec<_>>(),
            vec!["Window", "UserCustom", "MediaQueryList"]
        );

        // Second run is strictly idempotent
        let rerun = update_cargo_dependencies_with_cargo(
            &cargo_path,
            &[],
            &[],
            &cargo_deps,
            false,
            false,
        )
        .unwrap();
        assert!(!rerun.written);
        assert!(rerun.updated_deps.is_empty());
    }
}
