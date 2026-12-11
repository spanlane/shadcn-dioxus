use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use shadcn_dioxus_schema::{ComponentsJson, RegistryItemFile, RegistryItemType, is_safe_target};

/// Canonical configuration filename at the consumer project root.
pub const COMPONENTS_JSON_FILENAME: &str = "components.json";

/// Resolved filesystem paths derived from `ComponentsJson` aliases and `src_root`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPaths {
    pub project_root: PathBuf,
    pub src_root: PathBuf,
    pub components: PathBuf,
    pub ui: PathBuf,
    pub utils: PathBuf,
    pub lib: PathBuf,
    pub hooks: PathBuf,
    pub icons: PathBuf,
    pub tailwind_css: PathBuf,
}

impl ResolvedPaths {
    /// Resolves all project paths from `project_root` and `config`.
    pub fn from_config(project_root: &Path, config: &ComponentsJson) -> Self {
        let src_root_rel = config
            .aliases
            .src_root
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("src");
        let src_root = project_root.join(src_root_rel);

        let components = resolve_alias_to_dir(project_root, src_root_rel, &config.aliases.components);
        let ui = config
            .aliases
            .ui
            .as_deref()
            .map(|a| resolve_alias_to_dir(project_root, src_root_rel, a))
            .unwrap_or_else(|| components.join("ui"));
        let lib = config
            .aliases
            .lib
            .as_deref()
            .map(|a| resolve_alias_to_dir(project_root, src_root_rel, a))
            .unwrap_or_else(|| src_root.join("lib"));
        let hooks = config
            .aliases
            .hooks
            .as_deref()
            .map(|a| resolve_alias_to_dir(project_root, src_root_rel, a))
            .unwrap_or_else(|| src_root.join("hooks"));
        let utils = resolve_alias_to_rs_file(project_root, src_root_rel, &config.aliases.utils);
        let icons = components.join("icons.rs");
        let tailwind_css = project_root.join(&config.tailwind.css);

        Self {
            project_root: project_root.to_path_buf(),
            src_root,
            components,
            ui,
            utils,
            lib,
            hooks,
            icons,
            tailwind_css,
        }
    }
}

/// Returns a default `ComponentsJson` used for uninitialized `view`/`search` commands.
pub fn shadow_default_config() -> ComponentsJson {
    ComponentsJson::default()
}

/// Loads and validates `components.json` from `cwd`.
pub fn load_config(cwd: &Path) -> Result<ComponentsJson> {
    let path = cwd.join(COMPONENTS_JSON_FILENAME);
    let raw = fs::read_to_string(&path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let cfg: ComponentsJson = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse {}", path.display()))?;
    cfg.validate()
        .with_context(|| format!("invalid configuration in {}", path.display()))?;
    Ok(cfg)
}

/// Loads `components.json` if present, otherwise returns `(shadow_default_config(), false)`.
pub fn load_config_or_shadow(cwd: &Path) -> Result<(ComponentsJson, bool)> {
    let path = cwd.join(COMPONENTS_JSON_FILENAME);
    if path.exists() {
        Ok((load_config(cwd)?, true))
    } else {
        Ok((shadow_default_config(), false))
    }
}

/// Validates and writes `components.json` to `cwd`.
pub fn save_config(cwd: &Path, config: &ComponentsJson) -> Result<PathBuf> {
    config
        .validate()
        .context("cannot save invalid components.json")?;
    let path = cwd.join(COMPONENTS_JSON_FILENAME);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory {}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(config).context("failed to serialize components.json")?;
    fs::write(&path, format!("{json}\n"))
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(path)
}

/// Converts kebab-case names (e.g. `button-group`) to Rust `snake_case` (`button_group`).
pub fn kebab_to_snake_case(input: &str) -> String {
    input.replace('-', "_")
}

/// Maps a Rust module alias (e.g. `crate::components::ui` or `@/components/ui`) to a directory path.
pub fn resolve_alias_to_dir(project_root: &Path, src_root: &str, alias: &str) -> PathBuf {
    let mut rel = alias_to_relative_segments(alias);
    let src_segments: Vec<String> = src_root
        .replace('\\', "/")
        .split('/')
        .filter(|seg| !seg.is_empty() && *seg != ".")
        .map(kebab_to_snake_case)
        .collect();
    if !src_segments.is_empty() && rel.starts_with(&src_segments) {
        rel.drain(..src_segments.len());
    }
    let mut out = project_root.join(src_root);
    for seg in rel {
        out.push(seg);
    }
    out
}

/// Maps a Rust module alias (e.g. `crate::lib::utils`) to a `.rs` file path.
pub fn resolve_alias_to_rs_file(project_root: &Path, src_root: &str, alias: &str) -> PathBuf {
    let mut path = resolve_alias_to_dir(project_root, src_root, alias);
    if path.extension().and_then(|e| e.to_str()) != Some("rs") {
        let file_name = path
            .file_name()
            .map(|n| format!("{}.rs", n.to_string_lossy()))
            .unwrap_or_else(|| "mod.rs".to_string());
        path.set_file_name(file_name);
    }
    path
}

fn alias_to_relative_segments(alias: &str) -> Vec<String> {
    let trimmed = alias.trim();
    let without_prefix = trimmed
        .strip_prefix("crate::")
        .or_else(|| trimmed.strip_prefix("@/"))
        .or_else(|| trimmed.strip_prefix("~/"))
        .or_else(|| trimmed.strip_prefix("./"))
        .or_else(|| trimmed.strip_prefix('/'))
        .unwrap_or(trimmed);

    let normalized = without_prefix.replace("::", "/").replace('\\', "/");
    normalized
        .split('/')
        .filter(|seg| !seg.is_empty() && *seg != ".")
        .map(kebab_to_snake_case)
        .collect()
}

/// Resolves a `RegistryItemFile` to an absolute destination `PathBuf` inside `project_root`,
/// enforcing `shadcn_dioxus_schema::is_safe_target` fail-closed on both raw inputs and final paths.
pub fn resolve_item_file_target(
    project_root: &Path,
    config: &ComponentsJson,
    file: &RegistryItemFile,
) -> Result<PathBuf> {
    let root_str = project_root.to_string_lossy();

    // Fail-closed safety check on explicit target if provided.
    if let Some(raw_target) = file.target.as_deref().filter(|t| !t.trim().is_empty()) {
        if !is_safe_target(raw_target, &root_str) {
            bail!("unsafe target path rejected: `{raw_target}`");
        }
        let stripped = raw_target.strip_prefix("~/").unwrap_or(raw_target);
        let candidate = if Path::new(stripped).is_absolute() {
            PathBuf::from(stripped)
        } else {
            project_root.join(stripped)
        };
        let candidate_str = candidate.to_string_lossy();
        if !is_safe_target(&candidate_str, &root_str) {
            bail!("resolved target path escapes project root: `{candidate_str}`");
        }
        return Ok(candidate);
    }

    if file.item_type.requires_target() {
        bail!(
            "registry file `{}` of type `{}` requires an explicit `target` path",
            file.path,
            file.item_type.as_str()
        );
    }

    // Fail-closed safety check on raw `file.path`.
    if !is_safe_target(&file.path, &root_str) {
        bail!("unsafe registry file path rejected: `{}`", file.path);
    }

    let paths = ResolvedPaths::from_config(project_root, config);
    let norm_path = file.path.replace('\\', "/");
    let norm_path = norm_path.trim_start_matches("./").trim_start_matches('/');
    let src_root_rel = config
        .aliases
        .src_root
        .as_deref()
        .map(|s| s.trim().replace('\\', "/"))
        .map(|s| s.trim_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "src".to_string());
    let norm_path = strip_leading_src_prefix(norm_path, &src_root_rel);

    let candidate = match file.item_type {
        RegistryItemType::RegistryUi => {
            let rel = strip_known_prefixes(norm_path, &["components/ui/", "ui/"]);
            paths.ui.join(normalize_rust_rel_path(rel))
        }
        RegistryItemType::RegistryLib => {
            let rel = strip_known_prefixes(norm_path, &["lib/"]);
            let rel_norm = normalize_rust_rel_path(rel);
            if rel_norm == Path::new("utils.rs") {
                paths.utils
            } else {
                paths.lib.join(rel_norm)
            }
        }
        RegistryItemType::RegistryHook => {
            let rel = strip_known_prefixes(norm_path, &["hooks/"]);
            paths.hooks.join(normalize_rust_rel_path(rel))
        }
        RegistryItemType::RegistryComponent | RegistryItemType::RegistryBlock => {
            let rel = strip_known_prefixes(norm_path, &["components/", "blocks/"]);
            paths.components.join(normalize_rust_rel_path(rel))
        }
        _ => {
            let rel = strip_known_prefixes(norm_path, &["components/"]);
            paths.components.join(normalize_rust_rel_path(rel))
        }
    };

    let candidate_str = candidate.to_string_lossy();
    if !is_safe_target(&candidate_str, &root_str) {
        bail!("resolved file path escapes project root: `{candidate_str}`");
    }

    Ok(candidate)
}

fn strip_leading_src_prefix<'a>(path: &'a str, src_root_rel: &str) -> &'a str {
    let mut current = path;
    loop {
        if let Some(rest) = current.strip_prefix("src/") {
            current = rest;
            continue;
        }
        if src_root_rel != "src"
            && !src_root_rel.is_empty()
            && let Some(rest) = current.strip_prefix(src_root_rel)
            && let Some(after_slash) = rest.strip_prefix('/')
        {
            current = after_slash;
            continue;
        }
        break;
    }
    current
}

fn strip_known_prefixes<'a>(path: &'a str, prefixes: &[&str]) -> &'a str {
    for prefix in prefixes {
        if let Some(rest) = path.strip_prefix(prefix) {
            return rest;
        }
    }
    path
}

fn normalize_rust_rel_path(rel: &str) -> PathBuf {
    let mut out = PathBuf::new();
    let segments: Vec<&str> = rel.split('/').filter(|s| !s.is_empty() && *s != ".").collect();
    for (idx, seg) in segments.iter().enumerate() {
        let is_last = idx + 1 == segments.len();
        if is_last {
            if let Some(stem) = seg.strip_suffix(".rs") {
                out.push(format!("{}.rs", kebab_to_snake_case(stem)));
            } else {
                out.push(seg);
            }
        } else {
            out.push(kebab_to_snake_case(seg));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn load_save_and_shadow_config_round_trip() {
        let dir = TempDir::new().unwrap();

        let (shadow, loaded) = load_config_or_shadow(dir.path()).unwrap();
        assert!(!loaded);
        assert_eq!(shadow, shadow_default_config());
        assert_eq!(shadow.style, "nova");

        let mut cfg = shadow_default_config();
        cfg.style = "vega".to_string();
        cfg.aliases.ui = Some("crate::shared::ui".to_string());

        let saved_path = save_config(dir.path(), &cfg).unwrap();
        assert!(saved_path.exists());

        let (reloaded, loaded_after) = load_config_or_shadow(dir.path()).unwrap();
        assert!(loaded_after);
        assert_eq!(reloaded, cfg);
    }

    #[test]
    fn resolves_aliases_and_kebab_to_snake_case_targets() {
        let root = Path::new("/workspace/app");
        let cfg = ComponentsJson::default();
        let paths = ResolvedPaths::from_config(root, &cfg);

        assert_eq!(paths.src_root, root.join("src"));
        assert_eq!(paths.components, root.join("src/components"));
        assert_eq!(paths.ui, root.join("src/components/ui"));
        assert_eq!(paths.utils, root.join("src/lib/utils.rs"));
        assert_eq!(paths.hooks, root.join("src/hooks"));
        assert_eq!(paths.icons, root.join("src/components/icons.rs"));

        assert_eq!(kebab_to_snake_case("button-group"), "button_group");

        let ui_file = RegistryItemFile {
            path: "ui/button-group.rs".to_string(),
            content: Some(String::new()),
            item_type: RegistryItemType::RegistryUi,
            target: None,
        };
        let resolved = resolve_item_file_target(root, &cfg, &ui_file).unwrap();
        assert_eq!(resolved, root.join("src/components/ui/button_group.rs"));

        let utils_file = RegistryItemFile {
            path: "lib/utils.rs".to_string(),
            content: Some(String::new()),
            item_type: RegistryItemType::RegistryLib,
            target: None,
        };
        assert_eq!(
            resolve_item_file_target(root, &cfg, &utils_file).unwrap(),
            root.join("src/lib/utils.rs")
        );

        let icons_file = RegistryItemFile {
            path: "components/icons.rs".to_string(),
            content: Some(String::new()),
            item_type: RegistryItemType::RegistryComponent,
            target: None,
        };
        assert_eq!(
            resolve_item_file_target(root, &cfg, &icons_file).unwrap(),
            root.join("src/components/icons.rs")
        );
    }

    #[test]
    fn normalizes_leading_src_prefix_in_paths_and_aliases() {
        let root = Path::new("/workspace/app");
        let cfg = ComponentsJson::default();

        let cases = [
            (
                "src/ui/button-group.rs",
                RegistryItemType::RegistryUi,
                "src/components/ui/button_group.rs",
            ),
            (
                "src/components/ui/alert.rs",
                RegistryItemType::RegistryUi,
                "src/components/ui/alert.rs",
            ),
            (
                "src/utils.rs",
                RegistryItemType::RegistryLib,
                "src/lib/utils.rs",
            ),
            (
                "src/lib/utils.rs",
                RegistryItemType::RegistryLib,
                "src/lib/utils.rs",
            ),
            (
                "src/hooks/use_mobile.rs",
                RegistryItemType::RegistryHook,
                "src/hooks/use_mobile.rs",
            ),
            (
                "src/icons.rs",
                RegistryItemType::RegistryComponent,
                "src/components/icons.rs",
            ),
            (
                "src/blocks/login_01.rs",
                RegistryItemType::RegistryBlock,
                "src/components/login_01.rs",
            ),
        ];

        for (path, item_type, expected) in cases {
            let file = RegistryItemFile {
                path: path.to_string(),
                content: Some(String::new()),
                item_type,
                target: None,
            };
            assert_eq!(
                resolve_item_file_target(root, &cfg, &file).unwrap(),
                root.join(expected),
                "unexpected target for `{path}`"
            );
        }

        // Alias already starting with `src/` must not double-prefix `src/src/...`.
        let mut alias_cfg = ComponentsJson::default();
        alias_cfg.aliases.ui = Some("src/shared/ui".to_string());
        alias_cfg.aliases.components = "@/src/widgets".to_string();
        let alias_paths = ResolvedPaths::from_config(root, &alias_cfg);
        assert_eq!(alias_paths.ui, root.join("src/shared/ui"));
        assert_eq!(alias_paths.components, root.join("src/widgets"));
    }

    #[test]
    fn rejects_path_traversal_fail_closed() {
        let root = Path::new("/workspace/app");
        let cfg = ComponentsJson::default();

        for evil in [
            "../../evil.rs",
            "src/../../etc/passwd",
            "%2e%2e%2fevil.rs",
            "/etc/passwd",
            "~/../secret.rs",
        ] {
            let file_with_target = RegistryItemFile {
                path: "ui/button.rs".to_string(),
                content: Some(String::new()),
                item_type: RegistryItemType::RegistryFile,
                target: Some(evil.to_string()),
            };
            assert!(
                resolve_item_file_target(root, &cfg, &file_with_target).is_err(),
                "expected traversal target `{evil}` to be rejected"
            );

            let file_with_path = RegistryItemFile {
                path: evil.to_string(),
                content: Some(String::new()),
                item_type: RegistryItemType::RegistryUi,
                target: None,
            };
            assert!(
                resolve_item_file_target(root, &cfg, &file_with_path).is_err(),
                "expected traversal path `{evil}` to be rejected"
            );
        }
    }
}
