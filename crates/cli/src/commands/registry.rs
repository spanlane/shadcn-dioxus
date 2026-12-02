use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use shadcn_dioxus_schema::{
    Registry, RegistryConfigItem, RegistryItem, has_name_placeholder, is_safe_target,
    is_valid_namespace, resolve_github_registry_source, validate_registry_config,
};

use crate::cli::{RegistryAddArgs, RegistryArgs, RegistryCommand, RegistryValidateArgs};
use crate::commands::{build, resolve_cwd};
use crate::config::{COMPONENTS_JSON_FILENAME, load_config, load_config_or_shadow, save_config};
use crate::fetcher::RegistryClient;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ValidationDiagnostic {
    level: &'static str,
    source: String,
    message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ValidationReport {
    valid: bool,
    checked_files: Vec<String>,
    items: usize,
    diagnostics: Vec<ValidationDiagnostic>,
}

impl ValidationReport {
    fn new() -> Self {
        Self {
            valid: true,
            checked_files: Vec::new(),
            items: 0,
            diagnostics: Vec::new(),
        }
    }

    fn push_error(&mut self, source: impl Into<String>, message: impl Into<String>) {
        self.valid = false;
        self.diagnostics.push(ValidationDiagnostic {
            level: "error",
            source: source.into(),
            message: message.into(),
        });
    }
}

/// Executes `shadcn-dioxus registry <subcommand>`.
pub fn run(args: RegistryArgs) -> Result<()> {
    match args.command {
        RegistryCommand::Build(sub) => build::run(sub),
        RegistryCommand::Add(sub) => run_add(sub),
        RegistryCommand::Validate(sub) => run_validate(sub),
    }
}

fn run_add(args: RegistryAddArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let namespace = args.namespace.trim().to_string();
    let url = args.url.trim().to_string();

    if !is_valid_namespace(&namespace) {
        bail!(
            "invalid registry namespace `{namespace}` (must match `^@[A-Za-z0-9](?:[A-Za-z0-9-_]*[A-Za-z0-9])?$`)"
        );
    }
    if namespace.eq_ignore_ascii_case("@shadcn") {
        bail!("cannot override reserved namespace `@shadcn`");
    }
    if !has_name_placeholder(&url) {
        bail!("registry URL `{url}` must contain the `{{name}}` placeholder");
    }
    validate_env_var_syntax(&url, "url")?;

    let mut parsed_headers = BTreeMap::new();
    for raw in &args.headers {
        let Some((name, value)) = raw.split_once(':') else {
            bail!("invalid --header `{raw}` (expected `Name: Value`)");
        };
        let key = name.trim();
        let val = value.trim();
        if key.is_empty() {
            bail!("invalid --header `{raw}`: header name cannot be empty");
        }
        validate_env_var_syntax(val, &format!("header `{key}`"))?;
        parsed_headers.insert(key.to_string(), val.to_string());
    }

    let mut parsed_params = BTreeMap::new();
    for raw in &args.params {
        let Some((key, value)) = raw.split_once('=') else {
            bail!("invalid --param `{raw}` (expected `key=value`)");
        };
        let k = key.trim();
        let v = value.trim();
        if k.is_empty() {
            bail!("invalid --param `{raw}`: parameter key cannot be empty");
        }
        validate_env_var_syntax(v, &format!("param `{k}`"))?;
        parsed_params.insert(k.to_string(), v.to_string());
    }

    let mut config = load_config(&cwd)?;
    if config.registries.contains_key(&namespace) && !args.force {
        if !args.silent {
            println!(
                "Registry `{namespace}` already exists in {COMPONENTS_JSON_FILENAME}. Pass --force to overwrite."
            );
        }
        return Ok(());
    }

    let entry = if parsed_headers.is_empty() && parsed_params.is_empty() {
        RegistryConfigItem::Simple(url)
    } else {
        RegistryConfigItem::Advanced {
            url,
            params: (!parsed_params.is_empty()).then_some(parsed_params),
            headers: (!parsed_headers.is_empty()).then_some(parsed_headers),
        }
    };

    config.registries.insert(namespace.clone(), entry);
    config
        .validate()
        .context("updated components.json failed validation")?;
    let saved = save_config(&cwd, &config)?;

    if !args.silent {
        println!("Added registry `{namespace}` to {}", saved.display());
    }

    Ok(())
}

fn run_validate(args: RegistryValidateArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let mut report = ValidationReport::new();

    match args.target.as_deref().map(str::trim) {
        Some(target) if !target.is_empty() => {
            validate_explicit_target(&cwd, target, args.proxy.clone(), &mut report)?;
        }
        _ => {
            let reg_path = cwd.join("registry.json");
            let cfg_path = cwd.join(COMPONENTS_JSON_FILENAME);
            if !reg_path.exists() && !cfg_path.exists() {
                bail!(
                    "neither `registry.json` nor `{COMPONENTS_JSON_FILENAME}` found in {}",
                    cwd.display()
                );
            }
            if reg_path.is_file() {
                validate_local_file(&cwd, &reg_path, &mut report);
            }
            if cfg_path.is_file() {
                validate_components_json_registries(&cwd, None, &mut report);
            }
        }
    }

    emit_validation_report(&report, args.json)?;

    if !report.valid {
        let error_count = report
            .diagnostics
            .iter()
            .filter(|d| d.level == "error")
            .count();
        bail!("registry validation failed with {error_count} error(s)");
    }

    Ok(())
}

fn validate_explicit_target(
    cwd: &Path,
    target: &str,
    proxy: Option<String>,
    report: &mut ValidationReport,
) -> Result<()> {
    // 1. Namespaced registry in components.json (`@namespace`).
    if target.starts_with('@') {
        validate_components_json_registries(cwd, Some(target), report);
        return Ok(());
    }

    // 2. Explicit `github:owner/repo[#ref]` or implicit `owner/repo[#ref]` when not a local path.
    if let Some(stripped) = target.strip_prefix("github:") {
        validate_github_target(cwd, stripped, proxy, report);
        return Ok(());
    }

    let candidate_path = if Path::new(target).is_absolute() {
        PathBuf::from(target)
    } else {
        cwd.join(target)
    };

    if !candidate_path.exists() && !target.ends_with(".json") {
        match resolve_github_registry_source(target) {
            Ok(Some(_)) => {
                validate_github_target(cwd, target, proxy, report);
                return Ok(());
            }
            Err(err) => {
                report.push_error(target, err.to_string());
                return Ok(());
            }
            Ok(None) => {}
        }
    }

    // 3. Local file or directory.
    if candidate_path.is_dir() {
        let reg = candidate_path.join("registry.json");
        let idx = candidate_path.join("index.json");
        if reg.is_file() {
            validate_local_file(cwd, &reg, report);
        } else if idx.is_file() {
            validate_local_file(cwd, &idx, report);
        } else {
            report.push_error(
                candidate_path.display().to_string(),
                "directory does not contain `registry.json` or `index.json`",
            );
        }
    } else if candidate_path.is_file() {
        validate_local_file(cwd, &candidate_path, report);
    } else {
        report.push_error(
            target,
            format!("validation target not found: `{target}`"),
        );
    }

    Ok(())
}

fn validate_github_target(
    cwd: &Path,
    spec: &str,
    proxy: Option<String>,
    report: &mut ValidationReport,
) {
    let (config, _) = load_config_or_shadow(cwd).unwrap_or_else(|_| (Default::default(), false));
    let mut client = RegistryClient::new(cwd, config, None, proxy);
    validate_github_target_with_client(cwd, spec, &mut client, report);
}

fn validate_github_target_with_client(
    cwd: &Path,
    spec: &str,
    client: &mut RegistryClient,
    report: &mut ValidationReport,
) {
    let source = match resolve_github_registry_source(spec) {
        Ok(Some(src)) => src,
        Ok(None) => {
            report.push_error(
                spec,
                format!("invalid GitHub registry source `{spec}` (expected `owner/repo[#ref]`)"),
            );
            return;
        }
        Err(err) => {
            report.push_error(spec, err.to_string());
            return;
        }
    };

    let git_ref = source.git_ref.as_deref().unwrap_or("main");
    let raw_base = client.effective_github_raw_base();
    let headers = client.github_headers();
    let style = if client.config().style.trim().is_empty() {
        "nova"
    } else {
        client.config().style.as_str()
    };

    let candidates = [
        format!(
            "{raw_base}/{}/{}/{git_ref}/registry.json",
            source.owner, source.repo
        ),
        format!(
            "{raw_base}/{}/{}/{git_ref}/public/r/styles/{style}/registry.json",
            source.owner, source.repo
        ),
        format!(
            "{raw_base}/{}/{}/{git_ref}/public/r/registry.json",
            source.owner, source.repo
        ),
        format!(
            "{raw_base}/{}/{}/{git_ref}/public/r/index.json",
            source.owner, source.repo
        ),
    ];

    let mut last_err = None;
    for candidate in &candidates {
        match client.fetch_text(candidate, &headers) {
            Ok(raw) => {
                report.checked_files.push(candidate.clone());
                validate_manifest_json(candidate, cwd, cwd, &raw, false, report);
                return;
            }
            Err(err) => {
                last_err = Some((candidate.clone(), err));
            }
        }
    }

    let (failed_url, err) = last_err.expect("candidates is non-empty");
    report.checked_files.push(failed_url.clone());
    report.push_error(
        failed_url,
        format!(
            "failed to fetch GitHub registry `{}/{}` (ref `{git_ref}`): {err:#}",
            source.owner, source.repo
        ),
    );
}

fn validate_components_json_registries(
    cwd: &Path,
    only_namespace: Option<&str>,
    report: &mut ValidationReport,
) {
    let config = match load_config(cwd) {
        Ok(cfg) => cfg,
        Err(err) => {
            report.push_error(COMPONENTS_JSON_FILENAME, format!("{err:#}"));
            return;
        }
    };

    let env_lookup = |key: &str| std::env::var(key).ok();

    if let Some(ns) = only_namespace {
        let source_label = format!("{COMPONENTS_JSON_FILENAME}:{ns}");
        report.checked_files.push(source_label.clone());
        if !is_valid_namespace(ns) {
            report.push_error(&source_label, format!("invalid namespace `{ns}`"));
            return;
        }
        let Some(entry) = config.registries.get(ns) else {
            report.push_error(
                &source_label,
                format!("registry namespace `{ns}` is not configured in {COMPONENTS_JSON_FILENAME}"),
            );
            return;
        };
        validate_registry_config_entry(ns, entry, &source_label, env_lookup, report);
        return;
    }

    report.checked_files.push(COMPONENTS_JSON_FILENAME.to_string());
    for (ns, entry) in &config.registries {
        let source_label = format!("{COMPONENTS_JSON_FILENAME}:{ns}");
        if !is_valid_namespace(ns) {
            report.push_error(&source_label, format!("invalid namespace `{ns}`"));
            continue;
        }
        validate_registry_config_entry(ns, entry, &source_label, env_lookup, report);
    }
}

fn validate_registry_config_entry<F>(
    namespace: &str,
    entry: &RegistryConfigItem,
    source_label: &str,
    env_lookup: F,
    report: &mut ValidationReport,
) where
    F: Fn(&str) -> Option<String>,
{
    if !has_name_placeholder(entry.url()) {
        report.push_error(
            source_label,
            format!(
                "registry `{namespace}` URL `{}` is missing required `{{name}}` placeholder",
                entry.url()
            ),
        );
    }
    if let Err(err) = validate_env_var_syntax(entry.url(), "url") {
        report.push_error(source_label, err.to_string());
    }
    if let Some(headers) = entry.headers() {
        for (k, v) in headers {
            if let Err(err) = validate_env_var_syntax(v, &format!("header `{k}`")) {
                report.push_error(source_label, err.to_string());
            }
        }
    }
    if let Some(params) = entry.params() {
        for (k, v) in params {
            if let Err(err) = validate_env_var_syntax(v, &format!("param `{k}`")) {
                report.push_error(source_label, err.to_string());
            }
        }
    }
    if let Err(err) = validate_registry_config(namespace, entry, env_lookup) {
        report.push_error(source_label, err.to_string());
    }
}

fn validate_local_file(cwd: &Path, path: &Path, report: &mut ValidationReport) {
    let source_label = path.display().to_string();
    report.checked_files.push(source_label.clone());

    let raw = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            report.push_error(source_label, format!("failed to read file: {err}"));
            return;
        }
    };

    let base_dir = path.parent().unwrap_or(cwd);
    let check_missing_sources = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_none_or(|n| n != "index.json");

    validate_manifest_json(
        &source_label,
        base_dir,
        cwd,
        &raw,
        check_missing_sources,
        report,
    );
}

fn validate_manifest_json(
    source_label: &str,
    base_dir: &Path,
    cwd: &Path,
    raw: &str,
    check_missing_sources: bool,
    report: &mut ValidationReport,
) {
    if let Ok(registry) = serde_json::from_str::<Registry>(raw) {
        if let Err(err) = registry.validate() {
            report.push_error(source_label, err.to_string());
        }
        validate_items_slice(
            source_label,
            base_dir,
            cwd,
            &registry.items,
            check_missing_sources,
            report,
        );
        return;
    }

    if let Ok(items) = serde_json::from_str::<Vec<RegistryItem>>(raw) {
        validate_items_slice(
            source_label,
            base_dir,
            cwd,
            &items,
            check_missing_sources,
            report,
        );
        return;
    }

    if let Ok(item) = serde_json::from_str::<RegistryItem>(raw) {
        validate_items_slice(
            source_label,
            base_dir,
            cwd,
            &[item],
            check_missing_sources,
            report,
        );
        return;
    }

    report.push_error(
        source_label,
        "failed to parse JSON as a `Registry`, `Vec<RegistryItem>`, or `RegistryItem`",
    );
}

fn validate_items_slice(
    source_label: &str,
    base_dir: &Path,
    cwd: &Path,
    items: &[RegistryItem],
    check_missing_sources: bool,
    report: &mut ValidationReport,
) {
    let base_str = base_dir.to_string_lossy();
    let cwd_str = cwd.to_string_lossy();
    let mut seen_names: HashSet<String> = HashSet::new();

    for item in items {
        report.items += 1;

        if item.name.is_empty()
            || item.name.contains('/')
            || item.name.contains('\\')
            || !is_safe_target(&format!("{}.json", item.name), &cwd_str)
        {
            report.push_error(
                source_label,
                format!("item `{}` has unsafe name", item.name),
            );
        }

        if !seen_names.insert(item.name.clone()) {
            report.push_error(
                source_label,
                format!("duplicate registry item name `{}`", item.name),
            );
        }

        if let Err(err) = item.validate() {
            report.push_error(
                source_label,
                format!("item `{}` failed validation: {err}", item.name),
            );
        }

        if let Some(files) = &item.files {
            for file in files {
                if !is_safe_target(&file.path, &base_str) || !is_safe_target(&file.path, &cwd_str) {
                    report.push_error(
                        source_label,
                        format!(
                            "item `{}` has unsafe file path `{}`",
                            item.name, file.path
                        ),
                    );
                }

                if let Some(target) = &file.target {
                    if !is_safe_target(target, &cwd_str) {
                        report.push_error(
                            source_label,
                            format!(
                                "item `{}` has unsafe target path `{target}`",
                                item.name
                            ),
                        );
                    }
                }

                if check_missing_sources && file.content.is_none() {
                    let from_base = base_dir.join(&file.path);
                    let from_cwd = cwd.join(&file.path);
                    if !from_base.is_file() && !from_cwd.is_file() {
                        report.push_error(
                            source_label,
                            format!(
                                "item `{}` references missing source file `{}`",
                                item.name, file.path
                            ),
                        );
                    }
                }
            }
        }
    }
}

fn validate_env_var_syntax(value: &str, context: &str) -> Result<()> {
    let bytes = value.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'$' && bytes[i + 1] == b'{' {
            let start = i + 2;
            let Some(rel_end) = value[start..].find('}') else {
                bail!("unclosed `${{` environment variable placeholder in {context}");
            };
            let end = start + rel_end;
            let name = &value[start..end];
            if name.is_empty() {
                bail!("empty `${{}}` environment variable placeholder in {context}");
            }
            if !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                bail!(
                    "invalid environment variable placeholder `${{{name}}}` in {context}"
                );
            }
            i = end + 1;
            continue;
        }
        i += 1;
    }

    Ok(())
}

fn emit_validation_report(report: &ValidationReport, json_output: bool) -> Result<()> {
    if json_output {
        let json = serde_json::to_string_pretty(report)
            .context("failed to serialize validation report")?;
        println!("{json}");
        return Ok(());
    }

    if report.valid {
        println!(
            "Registry validation passed ({} target(s), {} item(s)).",
            report.checked_files.len(),
            report.items
        );
    } else {
        println!(
            "Registry validation failed ({} diagnostic(s)):",
            report.diagnostics.len()
        );
        for diag in &report.diagnostics {
            println!("  [{}] {}: {}", diag.level, diag.source, diag.message);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shadcn_dioxus_schema::{ComponentsJson, RegistryItemType};
    use tempfile::TempDir;

    #[test]
    fn validate_github_target_falls_back_to_public_r_registry_json_offline() {
        let dir = TempDir::new().unwrap();
        let fallback_dir = dir.path().join("acme/ui/main/public/r");
        fs::create_dir_all(&fallback_dir).unwrap();

        let manifest = Registry {
            schema: None,
            name: "acme-gh".to_string(),
            homepage: "https://acme.example.com".to_string(),
            include: None,
            items: vec![RegistryItem::new("button", RegistryItemType::RegistryUi)],
            pagination: None,
        };
        fs::write(
            fallback_dir.join("registry.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();

        let mut client = RegistryClient::new(dir.path(), ComponentsJson::default(), None, None)
            .with_github_raw_base(dir.path().to_string_lossy().into_owned());
        let mut report = ValidationReport::new();

        validate_github_target_with_client(dir.path(), "acme/ui", &mut client, &mut report);

        assert!(
            report.valid,
            "expected valid fallback report, got diagnostics: {:?}",
            report.diagnostics
        );
        assert_eq!(report.items, 1);
        assert_eq!(report.checked_files.len(), 1);
        assert!(report.checked_files[0].ends_with("acme/ui/main/public/r/registry.json"));
    }
}
