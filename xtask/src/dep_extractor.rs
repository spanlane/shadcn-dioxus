use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};
use cargo_metadata::{DependencyKind, MetadataCommand};
use registry_compiler::imports::{self, is_ignored_external_root};
use shadcn_dioxus_schema::CargoDependency;

/// Resolved metadata for a single direct Cargo dependency of `shadcn-dioxus-registry`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryCrateDep {
    /// Cargo package name (e.g. `"monoxus"`, `"web-sys"`).
    pub name: String,
    /// Cleaned semver version requirement (e.g. `"0.4.2"`, `"0.3"`, or `"*"`).
    pub version: String,
    /// Flat `"<name>@<version>"` or `"<name>"` entry for `RegistryItem.dependencies`.
    pub flat_spec: String,
    /// Sorted, deduplicated feature list declared in `crates/registry/Cargo.toml`.
    pub features: Vec<String>,
    /// `Some(false)` when `default-features = false`, otherwise `None`.
    pub default_features: Option<bool>,
    /// Optional platform target `cfg(...)` string (e.g. `cfg(target_arch = "wasm32")`).
    pub target: Option<String>,
}

impl RegistryCrateDep {
    /// Returns `true` when this dependency requires a structured [`CargoDependency`] entry
    /// (features, `default-features = false`, or platform `target` cfg).
    pub fn needs_cargo_dependency(&self) -> bool {
        !self.features.is_empty()
            || self.default_features == Some(false)
            || self.target.is_some()
    }

    /// Converts this resolved metadata entry into a schema [`CargoDependency`].
    pub fn to_cargo_dependency(&self) -> CargoDependency {
        CargoDependency {
            name: self.name.clone(),
            version: self.version.clone(),
            features: self.features.clone(),
            default_features: self.default_features,
            target: self.target.clone(),
        }
    }
}

/// Map from normalized Rust crate identifier (e.g. `monoxus`, `tw_merge`, `web_sys`)
/// to its declared dependency entries in `crates/registry/Cargo.toml`.
pub type RegistryCrateDeps = BTreeMap<String, Vec<RegistryCrateDep>>;

/// Result of extracting dependencies and canonicalizing imports in a Rust source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedSource {
    pub rewritten_source: String,
    pub registry_dependencies: Vec<String>,
    pub crate_dependencies: Vec<String>,
    pub cargo_dependencies: Vec<CargoDependency>,
}

/// Loads direct normal Cargo dependencies of `shadcn-dioxus-registry` via `cargo_metadata`,
/// preserving `features`, `uses_default_features`, and `target` cfg expressions.
pub fn load_registry_crate_deps(manifest_path: &Path) -> Result<RegistryCrateDeps> {
    let metadata = MetadataCommand::new()
        .manifest_path(manifest_path)
        .no_deps()
        .exec()
        .with_context(|| {
            format!(
                "failed to execute cargo metadata for {}",
                manifest_path.display()
            )
        })?;

    let canonical_manifest = manifest_path.canonicalize().ok();
    let pkg = metadata
        .packages
        .iter()
        .find(|p| p.name.as_str() == "shadcn-dioxus-registry")
        .or_else(|| {
            canonical_manifest.as_ref().and_then(|target| {
                metadata.packages.iter().find(|p| {
                    p.manifest_path.as_std_path().canonicalize().ok().as_ref() == Some(target)
                })
            })
        })
        .or_else(|| metadata.packages.first())
        .with_context(|| format!("no package found in metadata for {}", manifest_path.display()))?;

    let mut deps: RegistryCrateDeps = BTreeMap::new();
    for dep in &pkg.dependencies {
        if dep.kind != DependencyKind::Normal {
            continue;
        }
        let rust_ident = dep
            .rename
            .as_deref()
            .unwrap_or(&dep.name)
            .replace('-', "_");
        if is_ignored_external_root(&rust_ident) {
            continue;
        }

        let req_raw = dep.req.to_string();
        let req_clean = req_raw.strip_prefix('^').unwrap_or(&req_raw).trim();
        let version = if req_clean.is_empty() {
            "*".to_string()
        } else {
            req_clean.to_string()
        };
        let flat_spec = if req_clean.is_empty() || req_clean == "*" {
            dep.name.clone()
        } else {
            format!("{}@{}", dep.name, req_clean)
        };

        let mut features: Vec<String> = dep.features.clone();
        features.sort();
        features.dedup();

        let default_features = if dep.uses_default_features {
            None
        } else {
            Some(false)
        };
        let target = dep.target.as_ref().map(ToString::to_string);

        let entry = RegistryCrateDep {
            name: dep.name.clone(),
            version,
            flat_spec,
            features,
            default_features,
            target,
        };
        let list = deps.entry(rust_ident).or_default();
        if !list.contains(&entry) {
            list.push(entry);
        }
    }

    Ok(deps)
}

/// Parses a Rust source file via `registry_compiler`, rewrites internal registry imports to
/// canonical consumer alias paths losslessly, and extracts sorted, deduplicated
/// `registry_dependencies`, flat `crate_dependencies`, and structured `cargo_dependencies`
/// while skipping `#[cfg(test)]` items.
pub fn extract_and_rewrite_rust_source(
    source: &str,
    self_item_name: &str,
    registry_crate_deps: &RegistryCrateDeps,
) -> Result<ExtractedSource> {
    let extracted = imports::extract_and_rewrite_rust_source(source, self_item_name)?;

    let mut flat_deps: BTreeSet<String> = BTreeSet::new();
    let mut cargo_deps_by_key: BTreeMap<(String, Option<String>), CargoDependency> = BTreeMap::new();

    for ident in &extracted.external_crate_idents {
        let Some(entries) = registry_crate_deps.get(ident) else {
            continue;
        };
        for entry in entries {
            flat_deps.insert(entry.flat_spec.clone());
            if entry.needs_cargo_dependency() {
                let candidate = entry.to_cargo_dependency();
                let key = (candidate.name.clone(), candidate.target.clone());
                cargo_deps_by_key
                    .entry(key)
                    .and_modify(|existing| merge_cargo_dep(existing, &candidate))
                    .or_insert(candidate);
            }
        }
    }

    Ok(ExtractedSource {
        rewritten_source: extracted.rewritten_source,
        registry_dependencies: extracted.registry_dependencies,
        crate_dependencies: flat_deps.into_iter().collect(),
        cargo_dependencies: cargo_deps_by_key.into_values().collect(),
    })
}

/// Merges a `CargoDependency` with matching `(name, target)` into `existing`.
pub fn merge_cargo_dep(existing: &mut CargoDependency, incoming: &CargoDependency) {
    if existing.version == "*" && incoming.version != "*" {
        existing.version = incoming.version.clone();
    }
    if existing.default_features != incoming.default_features {
        // Default features enabled wins over `Some(false)` when merging requirements.
        existing.default_features = None;
    }
    let mut merged_features: BTreeSet<String> = existing.features.iter().cloned().collect();
    merged_features.extend(incoming.features.iter().cloned());
    existing.features = merged_features.into_iter().collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_crate_deps() -> RegistryCrateDeps {
        BTreeMap::from([
            (
                "monoxus".to_string(),
                vec![RegistryCrateDep {
                    name: "monoxus".to_string(),
                    version: "0.4.2".to_string(),
                    flat_spec: "monoxus@0.4.2".to_string(),
                    features: Vec::new(),
                    default_features: None,
                    target: None,
                }],
            ),
            (
                "tw_merge".to_string(),
                vec![RegistryCrateDep {
                    name: "tw_merge".to_string(),
                    version: "0.1".to_string(),
                    flat_spec: "tw_merge@0.1".to_string(),
                    features: Vec::new(),
                    default_features: None,
                    target: None,
                }],
            ),
        ])
    }

    #[test]
    fn rewrites_imports_paths_and_extracts_dependencies() {
        let src = r#"// Leading comment preserved losslessly.
use dioxus::prelude::*;
use crate::utils::cn2;
use crate::icons::Check;
use crate::ui::button_group::ButtonGroup;
use crate::hooks::use_mobile::use_is_mobile;
use crate::lib::format::fmt_date;

/// Doc comment stays intact.
#[component]
pub fn Demo() -> Element {
    let _mobile = use_is_mobile();
    let _inline = crate::utils::cn(["flex"]);
    let _ty: Option<crate::ui::badge::BadgeVariant> = None;
    rsx! {
        monoxus::Dialog::Root {
            ButtonGroup {
                class: cn2("flex", None),
                Check {}
            }
        }
    }
}
"#;

        let extracted =
            extract_and_rewrite_rust_source(src, "demo", &sample_crate_deps()).expect("extract");

        assert!(
            extracted
                .rewritten_source
                .contains("// Leading comment preserved losslessly.")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("/// Doc comment stays intact.")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::lib::utils::cn2;")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::components::icons::Check;")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::components::ui::button_group::ButtonGroup;")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::hooks::use_mobile::use_is_mobile;")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::lib::format::fmt_date;")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("let _inline = crate::lib::utils::cn([\"flex\"]);")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("Option<crate::components::ui::badge::BadgeVariant>")
        );

        assert_eq!(
            extracted.registry_dependencies,
            vec!["badge", "button-group", "icons", "use-mobile", "utils"]
        );
        assert_eq!(extracted.crate_dependencies, vec!["monoxus@0.4.2"]);
        assert!(extracted.cargo_dependencies.is_empty());
    }

    #[test]
    fn excludes_self_registry_dependency() {
        let src = r#"
use crate::ui::button_group::ButtonGroupItem;
use crate::utils::cn;

pub fn render() -> String {
    cn(["a"])
}
"#;

        let extracted =
            extract_and_rewrite_rust_source(src, "button-group", &sample_crate_deps())
                .expect("extract");
        assert_eq!(extracted.registry_dependencies, vec!["utils"]);
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::components::ui::button_group::ButtonGroupItem;")
        );
    }

    #[test]
    fn handles_grouped_crate_imports() {
        let src = r#"
use crate::{utils::cn, icons::ChevronDown, ui::{card::Card, dialog::Dialog}};
"#;

        let extracted =
            extract_and_rewrite_rust_source(src, "demo", &sample_crate_deps()).expect("extract");

        assert!(extracted.rewritten_source.contains(
            "use crate::{lib::utils::cn, components::icons::ChevronDown, components::ui::{card::Card, dialog::Dialog}};"
        ));
        assert_eq!(
            extracted.registry_dependencies,
            vec!["card", "dialog", "icons", "utils"]
        );
    }

    #[test]
    fn loads_real_registry_crate_deps_and_extracts_wasm_target_cargo_deps_for_sidebar_and_use_mobile() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root");
        let manifest = workspace_root.join("crates/registry/Cargo.toml");
        let deps = load_registry_crate_deps(&manifest).expect("load registry crate deps");

        assert!(deps.contains_key("monoxus"), "expected monoxus in {deps:?}");
        assert!(deps.contains_key("tw_merge"), "expected tw_merge in {deps:?}");
        assert_eq!(
            deps.get("shadcn_core")
                .and_then(|v| v.first())
                .map(|d| d.flat_spec.as_str()),
            Some("shadcn-core@0.1.0"),
            "expected shadcn-core@0.1.0 in {deps:?}"
        );
        assert!(!deps.contains_key("dioxus"), "dioxus must be excluded");

        let expected_web_sys_features = vec![
            "Document".to_string(),
            "Event".to_string(),
            "EventTarget".to_string(),
            "HtmlDocument".to_string(),
            "KeyboardEvent".to_string(),
            "MediaQueryList".to_string(),
            "Window".to_string(),
        ];

        for (item_name, rel_path) in [
            ("sidebar", "crates/registry/src/ui/sidebar.rs"),
            ("use-mobile", "crates/registry/src/hooks/use_mobile.rs"),
        ] {
            let src = std::fs::read_to_string(workspace_root.join(rel_path))
                .unwrap_or_else(|e| panic!("failed to read {rel_path}: {e}"));
            let extracted =
                extract_and_rewrite_rust_source(&src, item_name, &deps).expect("extract");

            assert!(
                extracted
                    .crate_dependencies
                    .iter()
                    .any(|d| d.starts_with("web-sys@")),
                "{item_name} must keep flat web-sys dependency, got: {:?}",
                extracted.crate_dependencies
            );
            assert!(
                extracted
                    .crate_dependencies
                    .iter()
                    .any(|d| d.starts_with("wasm-bindgen@")),
                "{item_name} must keep flat wasm-bindgen dependency, got: {:?}",
                extracted.crate_dependencies
            );

            let web_sys = extracted
                .cargo_dependencies
                .iter()
                .find(|d| d.name == "web-sys")
                .unwrap_or_else(|| {
                    panic!(
                        "{item_name} missing structured web-sys cargo_dependency: {:?}",
                        extracted.cargo_dependencies
                    )
                });
            assert_eq!(
                web_sys.target.as_deref(),
                Some("cfg(target_arch = \"wasm32\")")
            );
            assert_eq!(web_sys.features, expected_web_sys_features);
            assert_eq!(web_sys.default_features, None);

            let wasm_bindgen = extracted
                .cargo_dependencies
                .iter()
                .find(|d| d.name == "wasm-bindgen")
                .unwrap_or_else(|| {
                    panic!(
                        "{item_name} missing structured wasm-bindgen cargo_dependency: {:?}",
                        extracted.cargo_dependencies
                    )
                });
            assert_eq!(
                wasm_bindgen.target.as_deref(),
                Some("cfg(target_arch = \"wasm32\")")
            );
            assert!(wasm_bindgen.features.is_empty());
        }
    }
}
