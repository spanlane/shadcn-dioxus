use std::collections::BTreeMap;
#[cfg(test)]
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// Component verification archetype from `site/gui-diff-components.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentArchetype {
    Static,
    InlineStateful,
    PortalOverlay,
    BlockOrSpecial,
    DioxusOnly,
}

impl ComponentArchetype {
    #[cfg(test)]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Static => "static",
            Self::InlineStateful => "inline_stateful",
            Self::PortalOverlay => "portal_overlay",
            Self::BlockOrSpecial => "block_or_special",
            Self::DioxusOnly => "dioxus_only",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim() {
            "static" => Ok(Self::Static),
            "inline_stateful" => Ok(Self::InlineStateful),
            "portal_overlay" => Ok(Self::PortalOverlay),
            "block_or_special" => Ok(Self::BlockOrSpecial),
            "dioxus_only" => Ok(Self::DioxusOnly),
            other => bail!(
                "unknown archetype '{other}'; valid values: static, inline_stateful, portal_overlay, block_or_special, dioxus_only"
            ),
        }
    }
}

/// Comparison axis for `cargo xtask gui-diff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiffAxis {
    WebRef,
    NativeWeb,
}

impl DiffAxis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WebRef => "web-ref",
            Self::NativeWeb => "native-web",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim() {
            "web-ref" => Ok(Self::WebRef),
            "native-web" => Ok(Self::NativeWeb),
            other => bail!("unknown axis '{other}'; valid values: web-ref, native-web"),
        }
    }
}

/// Color scheme for `cargo xtask gui-diff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiffTheme {
    Light,
    Dark,
}

impl DiffTheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim() {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            other => bail!("unknown theme '{other}'; valid values: light, dark"),
        }
    }
}

/// Single component entry in `site/gui-diff-components.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentCatalogEntry {
    pub slug: String,
    pub archetype: ComponentArchetype,
    pub upstream_url: Option<String>,
    pub selector: String,
    pub nav_label: String,
    #[serde(default)]
    pub actions: Vec<String>,
    #[serde(default)]
    pub local_actions: Vec<String>,
    #[serde(default)]
    pub ref_actions: Vec<String>,
    #[serde(default)]
    pub capture_selector: Option<String>,
    #[serde(default)]
    pub dismiss: Option<String>,
    #[serde(default)]
    pub filmstrip_offsets: Vec<u64>,
    #[serde(default)]
    pub filmstrip_trigger: Option<String>,
}

/// Options for running `cargo xtask gui-diff`.
#[derive(Debug, Clone)]
pub struct GuiDiffOptions {
    pub components: Option<String>,
    pub archetype: Option<String>,
    pub axes: String,
    pub themes: String,
    pub spa_entry: String,
    pub native_pid: Option<u32>,
    pub run_name: Option<String>,
    pub dry_run: bool,
    pub include_filmstrip: bool,
}

/// Planned `gui-diff compare` invocation for one `(component, axis, theme)` tuple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedInvocation {
    pub slug: String,
    pub axis: DiffAxis,
    pub theme: DiffTheme,
    pub sub_run_name: String,
    pub args: Vec<String>,
}

/// Subset of `gui-diff`'s `MotionPairSummary` JSON schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionSummaryJson {
    pub local_animating: bool,
    pub ref_animating: bool,
    pub motion_mismatch: bool,
    #[serde(default)]
    pub motion_mismatch_reason: Option<String>,
    #[serde(default)]
    pub filmstrip_path: String,
}

/// Subset of `gui-diff`'s `AdhocTargetSummary` JSON schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdhocTargetSummaryJson {
    pub key: String,
    pub slug: String,
    pub diff_ratio: f64,
    pub mean_delta_e94: f64,
    #[serde(default)]
    pub structural_diffs: Vec<serde_json::Value>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub local_image: String,
    #[serde(default)]
    pub reference_image: String,
    #[serde(default)]
    pub composite_image: String,
    #[serde(default)]
    pub motion: Option<MotionSummaryJson>,
    #[serde(default)]
    pub passed: bool,
}

/// Subset of `gui-diff`'s `AdhocSummary` JSON schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdhocSummaryJson {
    #[serde(default)]
    pub local_source: String,
    #[serde(default)]
    pub reference_source: String,
    #[serde(default)]
    pub match_by: String,
    #[serde(default)]
    pub matched_count: usize,
    #[serde(default)]
    pub unmatched_local: Vec<String>,
    #[serde(default)]
    pub unmatched_reference: Vec<String>,
    #[serde(default)]
    pub passed: bool,
    #[serde(default)]
    pub exit_code: i32,
    #[serde(default)]
    pub failure_reasons: Vec<String>,
    #[serde(default)]
    pub targets: Vec<AdhocTargetSummaryJson>,
}

/// One aggregated execution result for a `(component, axis, theme)` invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentRunResult {
    pub component: String,
    pub axis: DiffAxis,
    pub theme: DiffTheme,
    pub sub_run_name: String,
    pub exit_code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<AdhocSummaryJson>,
}

/// Top-level `summary.json` written to `<OS_TMP>/gui-diff/<run_name>/summary.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregatedSummary {
    pub run_name: String,
    pub output_dir: String,
    pub total_invocations: usize,
    pub succeeded_invocations: usize,
    pub failed_invocations: usize,
    pub results: Vec<ComponentRunResult>,
}

/// Flattened row rendered in `report.md` (sorted worst-first).
#[derive(Debug, Clone, PartialEq)]
pub struct ReportRow {
    pub component: String,
    pub axis: DiffAxis,
    pub theme: DiffTheme,
    pub demo: String,
    pub diff_ratio: f64,
    pub mean_delta_e94: f64,
    pub structural_diffs: usize,
    pub motion_label: String,
    pub unmatched_label: String,
    pub composite_png: String,
}

/// Validates a single-segment `--run-name` slug (`[A-Za-z0-9._-]+`, no `/` or `..`).
pub fn validate_run_name(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("--run-name must not be empty");
    }
    if trimmed == "." || trimmed == ".." || trimmed.contains("..") {
        bail!("--run-name '{trimmed}' must not contain '..'");
    }
    if trimmed.contains('/') || trimmed.contains('\\') {
        bail!("--run-name '{trimmed}' must be a single path segment without path separators");
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        bail!("--run-name '{trimmed}' may only contain [A-Za-z0-9._-]");
    }
    Ok(trimmed.to_string())
}

/// Returns the default monotonic run name `components-<unix_secs>`.
pub fn default_run_name() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("components-{ts}")
}

/// Resolves `<OS_TMP>/gui-diff/<run_name>` and enforces strict OS-temp containment.
pub fn resolve_run_output_dir(run_name: &str) -> Result<PathBuf> {
    let safe_name = validate_run_name(run_name)?;
    let base = std::env::temp_dir().join("gui-diff");
    let out = base.join(&safe_name);
    if !out.starts_with(&base)
        || out
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        bail!(
            "refusing to write gui-diff artifacts outside {}: {}",
            base.display(),
            out.display()
        );
    }
    Ok(out)
}

/// Loads `site/gui-diff-components.json`.
pub fn load_catalog(catalog_path: &Path) -> Result<Vec<ComponentCatalogEntry>> {
    let raw = fs::read_to_string(catalog_path)
        .with_context(|| format!("failed to read {}", catalog_path.display()))?;
    let entries: Vec<ComponentCatalogEntry> = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse {}", catalog_path.display()))?;
    Ok(entries)
}

/// Parses comma-separated axes (`web-ref`, `native-web`).
pub fn parse_axes(csv: &str) -> Result<Vec<DiffAxis>> {
    let mut axes = Vec::new();
    for part in csv.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let axis = DiffAxis::parse(trimmed)?;
        if !axes.contains(&axis) {
            axes.push(axis);
        }
    }
    if axes.is_empty() {
        bail!("--axes must specify at least one axis (web-ref, native-web)");
    }
    Ok(axes)
}

/// Parses comma-separated themes (`light`, `dark`).
pub fn parse_themes(csv: &str) -> Result<Vec<DiffTheme>> {
    let mut themes = Vec::new();
    for part in csv.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let theme = DiffTheme::parse(trimmed)?;
        if !themes.contains(&theme) {
            themes.push(theme);
        }
    }
    if themes.is_empty() {
        bail!("--themes must specify at least one theme (light, dark)");
    }
    Ok(themes)
}

/// Filters catalog entries by optional `--components` CSV and optional `--archetype`.
pub fn select_components<'a>(
    catalog: &'a [ComponentCatalogEntry],
    components_csv: Option<&str>,
    archetype_raw: Option<&str>,
) -> Result<Vec<&'a ComponentCatalogEntry>> {
    let archetype_filter = match archetype_raw {
        Some(raw) => Some(ComponentArchetype::parse(raw)?),
        None => None,
    };

    let selected: Vec<&ComponentCatalogEntry> = if let Some(csv) = components_csv {
        let mut requested = Vec::new();
        for part in csv.split(',') {
            let slug = part.trim();
            if slug.is_empty() {
                continue;
            }
            if !requested.iter().any(|existing: &String| existing == slug) {
                requested.push(slug.to_string());
            }
        }
        if requested.is_empty() {
            bail!("--components must specify at least one component slug");
        }
        let by_slug: BTreeMap<&str, &ComponentCatalogEntry> =
            catalog.iter().map(|e| (e.slug.as_str(), e)).collect();
        let mut found = Vec::with_capacity(requested.len());
        for slug in &requested {
            let entry = by_slug.get(slug.as_str()).copied().ok_or_else(|| {
                anyhow::anyhow!("unknown component slug '{slug}' in --components")
            })?;
            found.push(entry);
        }
        found
    } else {
        catalog.iter().collect()
    };

    let filtered: Vec<&ComponentCatalogEntry> = selected
        .into_iter()
        .filter(|entry| archetype_filter.is_none_or(|arch| entry.archetype == arch))
        .collect();

    Ok(filtered)
}

/// Builds the exact `gui-diff` CLI argument vector for one `(entry, axis, theme)`.
/// Returns `None` when `axis == DiffAxis::WebRef` and `entry.upstream_url` is `None` (`dioxus_only`).
pub fn build_compare_invocation(
    entry: &ComponentCatalogEntry,
    axis: DiffAxis,
    theme: DiffTheme,
    spa_entry: &str,
    native_pid: Option<u32>,
    run_name: &str,
    include_filmstrip: bool,
) -> Option<PlannedInvocation> {
    let sub_run_name = format!(
        "{run_name}-{}-{}-{}",
        entry.slug,
        axis.as_str(),
        theme.as_str()
    );
    let mut args = vec!["compare".to_string()];

    match axis {
        DiffAxis::WebRef => {
            let upstream_url = entry.upstream_url.as_deref()?;
            args.extend([
                "--spa-entry".to_string(),
                spa_entry.to_string(),
                "--nav-click".to_string(),
                "Components".to_string(),
                "--nav-click".to_string(),
                entry.nav_label.clone(),
                "--reference".to_string(),
                upstream_url.to_string(),
                "--selector".to_string(),
                entry.selector.clone(),
                "--match-by".to_string(),
                "heading".to_string(),
                "--color-scheme".to_string(),
                theme.as_str().to_string(),
                "--json".to_string(),
                "--run-name".to_string(),
                sub_run_name.clone(),
            ]);
        }
        DiffAxis::NativeWeb => {
            args.push("--native".to_string());
            if let Some(pid) = native_pid {
                args.push("--native-pid".to_string());
                args.push(pid.to_string());
            }
            args.extend([
                "--native-route".to_string(),
                format!("/docs/components/{}", entry.slug),
                "--ref-spa-entry".to_string(),
                spa_entry.to_string(),
                "--ref-nav-click".to_string(),
                "Components".to_string(),
                "--ref-nav-click".to_string(),
                entry.nav_label.clone(),
                "--selector".to_string(),
                entry.selector.clone(),
                "--match-by".to_string(),
                "attr:data-lens-component".to_string(),
                "--color-scheme".to_string(),
                theme.as_str().to_string(),
                "--json".to_string(),
                "--run-name".to_string(),
                sub_run_name.clone(),
            ]);
        }
    }

    for action in &entry.actions {
        args.push("--action".to_string());
        args.push(action.clone());
    }
    for action in &entry.local_actions {
        args.push("--local-action".to_string());
        args.push(action.clone());
    }
    for action in &entry.ref_actions {
        args.push("--ref-action".to_string());
        args.push(action.clone());
    }
    if let Some(ref capture_selector) = entry.capture_selector {
        args.push("--capture-selector".to_string());
        args.push(capture_selector.clone());
    }
    if let Some(ref dismiss) = entry.dismiss {
        args.push("--dismiss".to_string());
        args.push(dismiss.clone());
    }
    if include_filmstrip && !entry.filmstrip_offsets.is_empty() {
        let offsets_csv = entry
            .filmstrip_offsets
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(",");
        args.push("--filmstrip".to_string());
        args.push(offsets_csv);
        if let Some(ref trigger) = entry.filmstrip_trigger {
            args.push("--trigger".to_string());
            args.push(trigger.clone());
        }
    }

    Some(PlannedInvocation {
        slug: entry.slug.clone(),
        axis,
        theme,
        sub_run_name,
        args,
    })
}

/// Plans all `gui-diff compare` invocations for the selected entries, axes, and themes.
pub fn plan_invocations(
    entries: &[&ComponentCatalogEntry],
    axes: &[DiffAxis],
    themes: &[DiffTheme],
    spa_entry: &str,
    native_pid: Option<u32>,
    run_name: &str,
    include_filmstrip: bool,
) -> Vec<PlannedInvocation> {
    let mut plans = Vec::new();
    for entry in entries {
        for &axis in axes {
            for &theme in themes {
                if let Some(plan) = build_compare_invocation(
                    entry,
                    axis,
                    theme,
                    spa_entry,
                    native_pid,
                    run_name,
                    include_filmstrip,
                ) {
                    plans.push(plan);
                }
            }
        }
    }
    plans
}

/// Formats a command line for human-readable `--dry-run` output.
pub fn format_dry_run_command(plan: &PlannedInvocation) -> String {
    let mut parts = Vec::with_capacity(plan.args.len() + 1);
    parts.push("gui-diff".to_string());
    for arg in &plan.args {
        if arg.contains(' ') || arg.contains('[') || arg.contains('\'') || arg.contains(',') {
            parts.push(format!("{arg:?}"));
        } else {
            parts.push(arg.clone());
        }
    }
    parts.join(" ")
}

/// Collects and sorts all target rows worst-first:
/// `diff_ratio` desc, tie-break `mean_delta_e94` desc, `structural_diffs` desc, then stable key asc.
pub fn build_ranked_report_rows(results: &[ComponentRunResult]) -> Vec<ReportRow> {
    let mut rows = Vec::new();
    for result in results {
        let Some(ref summary) = result.summary else {
            continue;
        };
        let unmatched_label = format!(
            "L:{}/R:{}",
            summary.unmatched_local.len(),
            summary.unmatched_reference.len()
        );
        for target in &summary.targets {
            let motion_label = match &target.motion {
                Some(m) if m.motion_mismatch => format!(
                    "mismatch(L:{}/R:{})",
                    m.local_animating, m.ref_animating
                ),
                Some(m) => format!("ok(L:{}/R:{})", m.local_animating, m.ref_animating),
                None => "-".to_string(),
            };
            rows.push(ReportRow {
                component: result.component.clone(),
                axis: result.axis,
                theme: result.theme,
                demo: target.key.clone(),
                diff_ratio: target.diff_ratio,
                mean_delta_e94: target.mean_delta_e94,
                structural_diffs: target.structural_diffs.len(),
                motion_label,
                unmatched_label: unmatched_label.clone(),
                composite_png: target.composite_image.clone(),
            });
        }
    }

    rows.sort_by(|a, b| {
        b.diff_ratio
            .total_cmp(&a.diff_ratio)
            .then_with(|| b.mean_delta_e94.total_cmp(&a.mean_delta_e94))
            .then_with(|| b.structural_diffs.cmp(&a.structural_diffs))
            .then_with(|| a.component.cmp(&b.component))
            .then_with(|| a.axis.as_str().cmp(b.axis.as_str()))
            .then_with(|| a.theme.as_str().cmp(b.theme.as_str()))
            .then_with(|| a.demo.cmp(&b.demo))
    });

    rows
}

/// Renders the worst-first Markdown `report.md` from aggregated results.
pub fn render_report_md(summary: &AggregatedSummary) -> String {
    let rows = build_ranked_report_rows(&summary.results);
    let mut out = String::new();
    out.push_str(&format!("# GUI Diff Report — `{}`\n\n", summary.run_name));
    out.push_str(&format!(
        "- Output dir: `{}`\n- Invocations: {} total ({} succeeded, {} failed)\n- Targets ranked: {}\n\n",
        summary.output_dir,
        summary.total_invocations,
        summary.succeeded_invocations,
        summary.failed_invocations,
        rows.len(),
    ));

    out.push_str(
        "| Component | Axis | Theme | Demo | DIFF% | dE94 | StructDiffs | Motion | Unmatched | Composite PNG |\n",
    );
    out.push_str(
        "| --- | --- | --- | --- | ---: | ---: | ---: | --- | --- | --- |\n",
    );
    for row in &rows {
        let escaped_demo = row.demo.replace('|', "\\|");
        let composite_cell = if row.composite_png.is_empty() {
            "-".to_string()
        } else {
            format!("`{}`", row.composite_png)
        };
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | {} | {:.2}% | {:.2} | {} | {} | {} | {} |\n",
            row.component,
            row.axis.as_str(),
            row.theme.as_str(),
            escaped_demo,
            row.diff_ratio * 100.0,
            row.mean_delta_e94,
            row.structural_diffs,
            row.motion_label,
            row.unmatched_label,
            composite_cell,
        ));
    }

    let failed: Vec<&ComponentRunResult> = summary
        .results
        .iter()
        .filter(|r| r.error.is_some())
        .collect();
    if !failed.is_empty() {
        out.push_str("\n## Errors\n\n");
        for item in failed {
            out.push_str(&format!(
                "- `{}` (`{}`, `{}`): {}\n",
                item.component,
                item.axis.as_str(),
                item.theme.as_str(),
                item.error.as_deref().unwrap_or("unknown error")
            ));
        }
    }

    out
}

/// Entry point for `cargo xtask gui-diff`.
pub fn run_gui_diff(workspace_root: &Path, opts: &GuiDiffOptions) -> Result<()> {
    let catalog_path = workspace_root.join("site/gui-diff-components.json");
    let catalog = load_catalog(&catalog_path)?;
    let selected = select_components(
        &catalog,
        opts.components.as_deref(),
        opts.archetype.as_deref(),
    )?;
    if selected.is_empty() {
        bail!("no components matched the requested filters");
    }

    let axes = parse_axes(&opts.axes)?;
    let themes = parse_themes(&opts.themes)?;
    let run_name = match opts.run_name.as_deref() {
        Some(raw) => validate_run_name(raw)?,
        None => default_run_name(),
    };

    let plans = plan_invocations(
        &selected,
        &axes,
        &themes,
        &opts.spa_entry,
        opts.native_pid,
        &run_name,
        opts.include_filmstrip,
    );

    if opts.dry_run {
        for plan in &plans {
            println!("{}", format_dry_run_command(plan));
        }
        return Ok(());
    }

    let out_dir = resolve_run_output_dir(&run_name)?;
    fs::create_dir_all(&out_dir)
        .with_context(|| format!("failed to create {}", out_dir.display()))?;

    let mut results = Vec::with_capacity(plans.len());
    let mut succeeded = 0usize;
    let mut failed = 0usize;

    for plan in &plans {
        let output = Command::new("gui-diff")
            .args(&plan.args)
            .output()
            .with_context(|| format!("failed to execute `gui-diff` for {}", plan.sub_run_name))?;
        let exit_code = output.status.code();
        let stdout_str = String::from_utf8_lossy(&output.stdout);
        let stderr_str = String::from_utf8_lossy(&output.stderr);

        match serde_json::from_str::<AdhocSummaryJson>(stdout_str.trim()) {
            Ok(parsed) => {
                succeeded += 1;
                results.push(ComponentRunResult {
                    component: plan.slug.clone(),
                    axis: plan.axis,
                    theme: plan.theme,
                    sub_run_name: plan.sub_run_name.clone(),
                    exit_code,
                    error: None,
                    summary: Some(parsed),
                });
            }
            Err(parse_err) => {
                failed += 1;
                let err_msg = format!(
                    "gui-diff exited with {:?}; failed to parse --json stdout ({parse_err}); stderr: {}",
                    exit_code,
                    stderr_str.trim()
                );
                eprintln!("[xtask gui-diff] ERROR ({}): {err_msg}", plan.sub_run_name);
                results.push(ComponentRunResult {
                    component: plan.slug.clone(),
                    axis: plan.axis,
                    theme: plan.theme,
                    sub_run_name: plan.sub_run_name.clone(),
                    exit_code,
                    error: Some(err_msg),
                    summary: None,
                });
            }
        }
    }

    let aggregated = AggregatedSummary {
        run_name: run_name.clone(),
        output_dir: out_dir.display().to_string(),
        total_invocations: plans.len(),
        succeeded_invocations: succeeded,
        failed_invocations: failed,
        results,
    };

    let summary_path = out_dir.join("summary.json");
    let report_path = out_dir.join("report.md");

    let summary_json =
        serde_json::to_string_pretty(&aggregated).context("failed to serialize summary.json")?;
    fs::write(&summary_path, summary_json)
        .with_context(|| format!("failed to write {}", summary_path.display()))?;

    let report_md = render_report_md(&aggregated);
    fs::write(&report_path, report_md)
        .with_context(|| format!("failed to write {}", report_path.display()))?;

    println!(
        "gui-diff run `{run_name}` complete ({succeeded}/{} succeeded, {failed} failed).",
        plans.len()
    );
    println!("  summary.json: {}", summary_path.display());
    println!("  report.md:    {}", report_path.display());

    Ok(())
}

/// Extracts `title:` from YAML frontmatter of a component markdown doc.
#[cfg(test)]
fn extract_frontmatter_title(md: &str) -> Option<String> {
    let mut lines = md.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    for line in lines {
        let trimmed = line.trim();
        if trimmed == "---" {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("title:") {
            let val = rest.trim().trim_matches('"').trim_matches('\'');
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask crate has workspace parent")
            .to_path_buf()
    }

    #[test]
    fn catalog_covers_all_73_component_docs_and_frontmatter_titles() {
        let root = workspace_root();
        let catalog_path = root.join("site/gui-diff-components.json");
        let docs_dir = root.join("site/content/components");

        let catalog = load_catalog(&catalog_path).expect("catalog JSON parses");
        assert_eq!(catalog.len(), 73, "catalog must contain all 73 components");

        let mut doc_titles: BTreeMap<String, String> = BTreeMap::new();
        for entry in fs::read_dir(&docs_dir).expect("read site/content/components") {
            let path = entry.expect("dir entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .expect("utf-8 stem")
                .to_string();
            let raw = fs::read_to_string(&path).expect("read md");
            let title = extract_frontmatter_title(&raw)
                .unwrap_or_else(|| panic!("missing frontmatter title in {}", path.display()));
            doc_titles.insert(slug, title);
        }
        assert_eq!(doc_titles.len(), 73, "expected 73 component markdown docs");

        let mut seen_slugs = BTreeSet::new();
        let mut counts = BTreeMap::new();
        for entry in &catalog {
            assert!(
                seen_slugs.insert(entry.slug.clone()),
                "duplicate slug '{}' in catalog",
                entry.slug
            );
            *counts.entry(entry.archetype.as_str()).or_insert(0usize) += 1;

            let expected_title = doc_titles
                .get(&entry.slug)
                .unwrap_or_else(|| panic!("extra slug '{}' not in site/content/components", entry.slug));
            assert_eq!(
                &entry.nav_label, expected_title,
                "nav_label mismatch for '{}'",
                entry.slug
            );

            if entry.archetype == ComponentArchetype::DioxusOnly {
                assert!(
                    entry.upstream_url.is_none(),
                    "dioxus_only component '{}' must have upstream_url = null",
                    entry.slug
                );
            } else {
                let expected_url =
                    format!("https://ui.shadcn.com/docs/components/base/{}", entry.slug);
                assert_eq!(
                    entry.upstream_url.as_deref(),
                    Some(expected_url.as_str()),
                    "unexpected upstream_url for '{}'",
                    entry.slug
                );
            }

            if entry.slug == "sidebar" {
                assert_eq!(entry.selector, "[data-slot='component-preview']");
            } else {
                assert_eq!(
                    entry.selector, "[data-slot='preview']",
                    "unexpected selector for '{}'",
                    entry.slug
                );
            }
        }

        let doc_slugs: BTreeSet<String> = doc_titles.keys().cloned().collect();
        assert_eq!(
            seen_slugs, doc_slugs,
            "catalog slugs must match site/content/components/*.md 1:1"
        );

        assert_eq!(counts.get("static"), Some(&21));
        assert_eq!(counts.get("inline_stateful"), Some(&22));
        assert_eq!(counts.get("portal_overlay"), Some(&15));
        assert_eq!(counts.get("block_or_special"), Some(&6));
        assert_eq!(counts.get("dioxus_only"), Some(&9));

        let by_slug: BTreeMap<&str, &ComponentCatalogEntry> =
            catalog.iter().map(|e| (e.slug.as_str(), e)).collect();

        assert_eq!(by_slug["sonner"].dismiss.as_deref(), Some("none"));
        assert_eq!(by_slug["toast"].dismiss.as_deref(), Some("none"));
        assert_eq!(
            by_slug["alert-dialog"].dismiss.as_deref(),
            Some("click:[data-slot='alert-dialog-cancel']")
        );
        assert!(
            by_slug["date-picker"]
                .local_actions
                .iter()
                .any(|a| a.contains(',')),
            "date-picker local_actions must include comma trigger selector"
        );
        assert!(
            by_slug["date-picker"]
                .ref_actions
                .iter()
                .any(|a| a.contains(',')),
            "date-picker ref_actions must include comma trigger selector"
        );
        assert_eq!(by_slug["accordion"].filmstrip_offsets, vec![0, 150, 350, 600]);
        assert_eq!(
            by_slug["accordion"].filmstrip_trigger.as_deref(),
            Some("click:[data-slot='accordion-trigger']")
        );
        assert_eq!(
            by_slug["collapsible"].filmstrip_offsets,
            vec![0, 150, 350, 600]
        );
        assert_eq!(
            by_slug["collapsible"].filmstrip_trigger.as_deref(),
            Some("click:[data-slot='collapsible-trigger']")
        );
    }

    #[test]
    fn dry_run_arg_generation_for_representative_components() {
        let root = workspace_root();
        let catalog = load_catalog(&root.join("site/gui-diff-components.json")).unwrap();
        let selected = select_components(
            &catalog,
            Some("alert,card,accordion,alert-dialog,date-picker,toast,sidebar,sonner"),
            None,
        )
        .unwrap();
        let axes = parse_axes("web-ref,native-web").unwrap();
        let themes = parse_themes("light").unwrap();

        let plans = plan_invocations(
            &selected,
            &axes,
            &themes,
            "http://127.0.0.1:8080",
            Some(4242),
            "test-run",
            true,
        );

        // 7 shared components * 2 axes + 1 dioxus_only (sonner) * 1 axis = 15 plans.
        assert_eq!(plans.len(), 15);
        assert!(
            !plans
                .iter()
                .any(|p| p.slug == "sonner" && p.axis == DiffAxis::WebRef),
            "dioxus_only component must skip web-ref axis"
        );

        let find_plan = |slug: &str, axis: DiffAxis| -> &PlannedInvocation {
            plans
                .iter()
                .find(|p| p.slug == slug && p.axis == axis)
                .unwrap_or_else(|| panic!("missing plan for {slug} / {}", axis.as_str()))
        };

        // alert web-ref & native-web
        let alert_web = find_plan("alert", DiffAxis::WebRef);
        assert!(alert_web.args.windows(2).any(|w| w == ["--match-by", "heading"]));
        assert!(alert_web.args.windows(2).any(|w| w == ["--nav-click", "Components"]));
        assert!(alert_web.args.windows(2).any(|w| w == ["--nav-click", "Alert"]));
        assert!(alert_web.args.windows(2).any(|w| {
            w == [
                "--reference",
                "https://ui.shadcn.com/docs/components/base/alert",
            ]
        }));

        let alert_native = find_plan("alert", DiffAxis::NativeWeb);
        assert!(alert_native.args.contains(&"--native".to_string()));
        assert!(alert_native.args.windows(2).any(|w| w == ["--native-pid", "4242"]));
        assert!(alert_native
            .args
            .windows(2)
            .any(|w| w == ["--native-route", "/docs/components/alert"]));
        assert!(alert_native
            .args
            .windows(2)
            .any(|w| w == ["--match-by", "attr:data-lens-component"]));

        // card
        let card_web = find_plan("card", DiffAxis::WebRef);
        assert!(card_web.args.windows(2).any(|w| w == ["--selector", "[data-slot='preview']"]));

        // accordion filmstrip
        let acc_web = find_plan("accordion", DiffAxis::WebRef);
        assert!(acc_web.args.windows(2).any(|w| w == ["--filmstrip", "0,150,350,600"]));
        assert!(acc_web
            .args
            .windows(2)
            .any(|w| w == ["--trigger", "click:[data-slot='accordion-trigger']"]));

        // alert-dialog overlay + explicit cancel dismiss
        let ad_web = find_plan("alert-dialog", DiffAxis::WebRef);
        assert!(ad_web
            .args
            .windows(2)
            .any(|w| {
                w == [
                    "--action",
                    "click:[data-slot='alert-dialog-trigger'], [data-slot='button'], button",
                ]
            }));
        assert!(ad_web
            .args
            .windows(2)
            .any(|w| w == ["--capture-selector", "[data-slot='alert-dialog-content']"]));
        assert!(ad_web
            .args
            .windows(2)
            .any(|w| w == ["--dismiss", "click:[data-slot='alert-dialog-cancel']"]));

        // date-picker local_actions / ref_actions
        let dp_web = find_plan("date-picker", DiffAxis::WebRef);
        assert!(dp_web.args.windows(2).any(|w| {
            w == [
                "--local-action",
                "click:[data-slot='date-picker-trigger'], [data-slot='popover-trigger']",
            ]
        }));
        assert!(dp_web.args.windows(2).any(|w| {
            w == ["--ref-action", "click:[data-slot='popover-trigger'], button"]
        }));

        // toast dismiss=none
        let toast_web = find_plan("toast", DiffAxis::WebRef);
        assert!(toast_web.args.windows(2).any(|w| w == ["--dismiss", "none"]));

        // sidebar block selector
        let sidebar_web = find_plan("sidebar", DiffAxis::WebRef);
        assert!(sidebar_web
            .args
            .windows(2)
            .any(|w| w == ["--selector", "[data-slot='component-preview']"]));

        // include_filmstrip = false omits --filmstrip/--trigger
        let no_fs_plans = plan_invocations(
            &selected,
            &[DiffAxis::WebRef],
            &[DiffTheme::Light],
            "http://127.0.0.1:8080",
            None,
            "test-run",
            false,
        );
        let acc_no_fs = no_fs_plans.iter().find(|p| p.slug == "accordion").unwrap();
        assert!(!acc_no_fs.args.contains(&"--filmstrip".to_string()));
        assert!(!acc_no_fs.args.contains(&"--trigger".to_string()));
    }

    #[test]
    fn report_md_ranks_targets_worst_first_with_tie_breakers() {
        let make_target = |key: &str, diff_ratio: f64, de94: f64, struct_diffs: usize| {
            AdhocTargetSummaryJson {
                key: key.to_string(),
                slug: key.to_lowercase(),
                diff_ratio,
                mean_delta_e94: de94,
                structural_diffs: vec![serde_json::json!({"kind": "x"}); struct_diffs],
                warnings: vec![],
                local_image: format!("/tmp/{key}-local.png"),
                reference_image: format!("/tmp/{key}-ref.png"),
                composite_image: format!("/tmp/{key}-composite.png"),
                motion: None,
                passed: diff_ratio < 0.01,
            }
        };

        let aggregated = AggregatedSummary {
            run_name: "rank-test".to_string(),
            output_dir: "/tmp/gui-diff/rank-test".to_string(),
            total_invocations: 2,
            succeeded_invocations: 2,
            failed_invocations: 0,
            results: vec![
                ComponentRunResult {
                    component: "alert".to_string(),
                    axis: DiffAxis::WebRef,
                    theme: DiffTheme::Light,
                    sub_run_name: "rank-test-alert-web-ref-light".to_string(),
                    exit_code: Some(0),
                    error: None,
                    summary: Some(AdhocSummaryJson {
                        local_source: "http://127.0.0.1:8080".to_string(),
                        reference_source: "https://ui.shadcn.com/docs/components/base/alert"
                            .to_string(),
                        match_by: "heading".to_string(),
                        matched_count: 2,
                        unmatched_local: vec![],
                        unmatched_reference: vec![],
                        passed: true,
                        exit_code: 0,
                        failure_reasons: vec![],
                        targets: vec![
                            make_target("LowDiff", 0.01, 2.0, 0),
                            make_target("TieLowStruct", 0.10, 5.0, 1),
                        ],
                    }),
                },
                ComponentRunResult {
                    component: "card".to_string(),
                    axis: DiffAxis::WebRef,
                    theme: DiffTheme::Light,
                    sub_run_name: "rank-test-card-web-ref-light".to_string(),
                    exit_code: Some(0),
                    error: None,
                    summary: Some(AdhocSummaryJson {
                        local_source: "http://127.0.0.1:8080".to_string(),
                        reference_source: "https://ui.shadcn.com/docs/components/base/card"
                            .to_string(),
                        match_by: "heading".to_string(),
                        matched_count: 3,
                        unmatched_local: vec![],
                        unmatched_reference: vec!["Spacing".to_string(), "Spacing #2".to_string()],
                        passed: false,
                        exit_code: 1,
                        failure_reasons: vec![],
                        targets: vec![
                            make_target("TieHighStruct", 0.10, 5.0, 4),
                            make_target("TieHighDe94", 0.10, 8.5, 0),
                            make_target("WorstDiff", 0.42, 1.0, 0),
                        ],
                    }),
                },
            ],
        };

        let rows = build_ranked_report_rows(&aggregated.results);
        let ordered_demos: Vec<&str> = rows.iter().map(|r| r.demo.as_str()).collect();
        assert_eq!(
            ordered_demos,
            vec![
                "WorstDiff",
                "TieHighDe94",
                "TieHighStruct",
                "TieLowStruct",
                "LowDiff",
            ]
        );

        let md = render_report_md(&aggregated);
        assert!(md.contains("| Component | Axis | Theme | Demo | DIFF% | dE94 | StructDiffs | Motion | Unmatched | Composite PNG |"));
        let pos_worst = md.find("WorstDiff").unwrap();
        let pos_de94 = md.find("TieHighDe94").unwrap();
        let pos_struct = md.find("TieHighStruct").unwrap();
        let pos_low_struct = md.find("TieLowStruct").unwrap();
        let pos_low = md.find("LowDiff").unwrap();
        assert!(pos_worst < pos_de94);
        assert!(pos_de94 < pos_struct);
        assert!(pos_struct < pos_low_struct);
        assert!(pos_low_struct < pos_low);
        assert!(md.contains("L:0/R:2"));
    }

    #[test]
    fn run_name_and_os_temp_output_dir_reject_path_traversal() {
        assert!(validate_run_name("components-123").is_ok());
        assert!(validate_run_name("e2e_alert.v1").is_ok());

        for bad in [
            "",
            "   ",
            ".",
            "..",
            "../repo-escape",
            "foo/bar",
            "foo\\bar",
            "a..b",
            "/tmp/abs",
            "bad space",
        ] {
            assert!(
                validate_run_name(bad).is_err(),
                "expected validate_run_name({bad:?}) to fail"
            );
            assert!(
                resolve_run_output_dir(bad).is_err(),
                "expected resolve_run_output_dir({bad:?}) to fail"
            );
        }

        let resolved = resolve_run_output_dir("e2e-alert").expect("valid run dir");
        assert!(resolved.starts_with(std::env::temp_dir().join("gui-diff")));
        assert_eq!(
            resolved.file_name().and_then(|s| s.to_str()),
            Some("e2e-alert")
        );
    }
}
