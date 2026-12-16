#![forbid(unsafe_code)]

mod builder;
mod dep_extractor;
mod docs_parity;
mod flat_emitter;
mod flat_lint;
mod gui_diff;
mod style_compiler;
mod themes_colors;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "xtask",
    version,
    about = "Workspace registry compiler, 8-style .cn-* expander, and target-neutral flat-utility AST emitter."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Emit deterministic sorted 8-style flat-utility lookup tables to this Rust file path.
    #[arg(long, value_name = "OUT_RS")]
    emit_style_tables: Option<PathBuf>,

    /// Emit AST-rewritten component modules + `mod.rs` into this directory.
    #[arg(long, value_name = "OUT_DIR")]
    emit_components: Option<PathBuf>,

    /// Target primitive crate identifier replacing `monoxus::` paths (required with `--emit-components`).
    #[arg(long, value_name = "IDENT")]
    primitive_crate: Option<String>,

    /// Comma-separated list of component module stems to exclude from `--emit-components`.
    #[arg(long, value_name = "CSV")]
    exclude: Option<String>,

    /// Comma-separated list of primitive props to omit when emitting components (e.g. `agent`).
    #[arg(long, value_name = "CSV")]
    omit_primitive_props: Option<String>,

    /// Comma-separated list of crate-internal shim modules re-exported as `pub(crate) use crate::<m>;` in `mod.rs`.
    #[arg(long, value_name = "CSV")]
    internal_shim: Option<String>,

    /// Enforce fail-closed flat-utility CSSOM lint on emitted style tables and/or component sources.
    #[arg(long)]
    lint_flat_utility: bool,

    /// Optional path to the registry crate directory (defaults to `<workspace>/crates/registry`).
    #[arg(long)]
    registry_dir: Option<PathBuf>,

    /// Optional path to the style CSS directory (defaults to `<workspace>/crates/registry/styles`).
    #[arg(long)]
    styles_dir: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Compile the component registry across one or more styles into static JSON artifacts.
    BuildRegistry {
        /// Output directory for compiled registry JSON artifacts.
        #[arg(long, default_value = "site/public/r")]
        output: PathBuf,
        /// Comma-separated list of styles to build, or "all" for all 8 styles.
        #[arg(long, default_value = "all")]
        styles: String,
        /// Optional path to the registry crate directory (defaults to `<workspace>/crates/registry`).
        #[arg(long)]
        registry_dir: Option<PathBuf>,
    },
    /// Audit all 8 vendored style CSS sheets for Blitz compatibility and normalization stats.
    AuditStyles {
        /// Directory containing `style-<name>.css` files (defaults to `<workspace>/crates/registry/styles`).
        #[arg(long)]
        styles_dir: Option<PathBuf>,
    },
    /// Audit `site/content/components/*.md` and `site/src/demos` against upstream `reference/shadcn-ui` Base UI `.mdx`/`.tsx` files.
    AuditDocsParity {
        /// Directory containing local component docs (defaults to `<workspace>/site/content/components`).
        #[arg(long)]
        site_docs_dir: Option<PathBuf>,
        /// Directory containing upstream Base UI docs (defaults to `<workspace>/../reference/shadcn-ui/apps/v4/content/docs/components/base`).
        #[arg(long)]
        reference_docs_dir: Option<PathBuf>,
        /// Skip upstream reference diffs with a warning when `reference_docs_dir` is absent (still runs local Usage & SSoT `links:` checks).
        #[arg(long, default_value_t = false)]
        allow_missing_reference: bool,
    },
    /// Audit CLI asset parity, SSoT URLs, Worker dep pins, and compiled registry invariants.
    AuditCliParity {
        /// Optional path to compiled registry directory (defaults to `<workspace>/site/public/r`).
        #[arg(long)]
        registry_output: Option<PathBuf>,
    },
    /// Run component-wide dual-host `gui-diff compare` sweeps using `site/gui-diff-components.json`.
    GuiDiff {
        /// Optional comma-separated component slugs (e.g. `alert,card,accordion`).
        #[arg(long, value_name = "CSV")]
        components: Option<String>,
        /// Optional archetype filter (`static`, `inline_stateful`, `portal_overlay`, `block_or_special`, `dioxus_only`).
        #[arg(long, value_name = "NAME")]
        archetype: Option<String>,
        /// Comma-separated comparison axes (`web-ref`, `native-web`).
        #[arg(long, value_name = "CSV", default_value = "web-ref,native-web")]
        axes: String,
        /// Comma-separated color schemes (`light`, `dark`).
        #[arg(long, value_name = "CSV", default_value = "light")]
        themes: String,
        /// Local Web SPA entry URL.
        #[arg(long, value_name = "URL", default_value = "http://127.0.0.1:8080")]
        spa_entry: String,
        /// Optional explicit Blitz Native PID forwarded as `--native-pid`.
        #[arg(long, value_name = "PID")]
        native_pid: Option<u32>,
        /// Optional single-segment run name (`[A-Za-z0-9._-]+`, written under `<OS_TMP>/gui-diff/<run_name>`).
        #[arg(long, value_name = "SLUG")]
        run_name: Option<String>,
        /// Print planned `gui-diff compare` commands without executing.
        #[arg(long, default_value_t = false)]
        dry_run: bool,
        /// Include `--filmstrip` / `--trigger` for catalog entries that define motion offsets.
        #[arg(
            long,
            default_value_t = true,
            action = clap::ArgAction::Set,
            num_args = 0..=1,
            default_missing_value = "true"
        )]
        include_filmstrip: bool,
    },
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn parse_csv_set(raw: Option<&str>) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    if let Some(csv) = raw {
        for part in csv.split(',') {
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                set.insert(trimmed.to_string());
            }
        }
    }
    set
}

fn parse_styles_arg(raw: &str) -> Result<Vec<String>> {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("all") {
        return Ok(style_compiler::STYLES
            .iter()
            .map(|(name, _)| (*name).to_string())
            .collect());
    }

    let mut styles = Vec::new();
    for part in trimmed.split(',') {
        let name = part.trim();
        if name.is_empty() {
            continue;
        }
        if !style_compiler::STYLES.iter().any(|(known, _)| *known == name) {
            let valid: Vec<&str> = style_compiler::STYLES.iter().map(|(n, _)| *n).collect();
            bail!("unknown style '{name}'; valid values: all, {}", valid.join(", "));
        }
        if !styles.iter().any(|existing: &String| existing == name) {
            styles.push(name.to_string());
        }
    }

    if styles.is_empty() {
        bail!("--styles must specify 'all' or at least one style name");
    }

    Ok(styles)
}

fn run_audit_styles(styles_dir: &Path) -> Result<()> {
    println!(
        "| Style | Label | Rules | Skipped | `has-*` | `:has(` | `oklch(from)` | `backdrop-blur` | Norm `invalid` | Norm `disabled` |"
    );
    println!(
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    );

    let mut total_rules = 0usize;
    let mut total_skipped = 0usize;
    let mut total_has_variant = 0usize;
    let mut total_raw_has = 0usize;
    let mut total_relative_oklch = 0usize;
    let mut total_backdrop_blur = 0usize;
    let mut total_norm_invalid = 0usize;
    let mut total_norm_disabled = 0usize;

    for (name, label) in style_compiler::STYLES {
        let css_path = styles_dir.join(format!("style-{name}.css"));
        let css = fs::read_to_string(&css_path)
            .with_context(|| format!("failed to read {}", css_path.display()))?;
        let report = style_compiler::audit_style_css(name, &css)
            .with_context(|| format!("failed to audit style '{name}'"))?;

        total_rules += report.rule_count;
        total_skipped += report.skipped_selectors.len();
        total_has_variant += report.has_variant_count;
        total_raw_has += report.raw_has_count;
        total_relative_oklch += report.relative_oklch_count;
        total_backdrop_blur += report.backdrop_blur_count;
        total_norm_invalid += report.normalized_invalid_count;
        total_norm_disabled += report.normalized_disabled_count;

        println!(
            "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            report.style,
            label,
            report.rule_count,
            report.skipped_selectors.len(),
            report.has_variant_count,
            report.raw_has_count,
            report.relative_oklch_count,
            report.backdrop_blur_count,
            report.normalized_invalid_count,
            report.normalized_disabled_count,
        );
    }

    println!(
        "| **Total** | 8 styles | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** | **{}** |",
        total_rules,
        total_skipped,
        total_has_variant,
        total_raw_has,
        total_relative_oklch,
        total_backdrop_blur,
        total_norm_invalid,
        total_norm_disabled,
    );

    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = workspace_root();

    if let Some(command) = cli.command {
        return match command {
            Command::BuildRegistry {
                output,
                styles,
                registry_dir,
            } => {
                let resolved_styles = parse_styles_arg(&styles)?;
                let registry_dir = registry_dir.unwrap_or_else(|| root.join("crates/registry"));
                let summary = builder::build_registry(&builder::BuildOptions {
                    registry_dir,
                    output_dir: output.clone(),
                    styles: resolved_styles,
                })?;
                println!(
                    "Built registry into {}: {} styles, {} items/style, {} base colors, {} themes.",
                    output.display(),
                    summary.styles_built,
                    summary.items_per_style,
                    summary.base_colors_written,
                    summary.themes_written,
                );
                Ok(())
            }
            Command::AuditStyles { styles_dir } => {
                let styles_dir =
                    styles_dir.unwrap_or_else(|| root.join("crates/registry/styles"));
                run_audit_styles(&styles_dir)
            }
            Command::AuditDocsParity {
                site_docs_dir,
                reference_docs_dir,
                allow_missing_reference,
            } => {
                let site_docs_dir =
                    site_docs_dir.unwrap_or_else(|| root.join("site/content/components"));
                let reference_docs_dir = reference_docs_dir.unwrap_or_else(|| {
                    root.join("../reference/shadcn-ui/apps/v4/content/docs/components/base")
                });
                let summary = docs_parity::run_audit_docs_parity(
                    &site_docs_dir,
                    &reference_docs_dir,
                    allow_missing_reference,
                )?;
                if summary.reference_skipped {
                    println!(
                        "Docs parity audit (local-only mode; reference dir missing): {} local docs checked (Usage 2-block & SSoT links).",
                        summary.local_docs_checked,
                    );
                } else {
                    println!(
                        "Docs parity audit passed (4-axis): {} shared ({} strict 1:1 previews, {} allowlisted), {} local-only, {} deferred reference-only, {} demos checked.",
                        summary.shared_pages,
                        summary.strict_identical_pages,
                        summary.allowlisted_pages,
                        summary.local_only_pages,
                        summary.reference_only_pages,
                        summary.demos_checked,
                    );
                }
                Ok(())
            }
            Command::AuditCliParity { registry_output } => {
                let registry_out = registry_output.unwrap_or_else(|| root.join("site/public/r"));
                run_audit_cli_parity(&root, &registry_out)
            }
            Command::GuiDiff {
                components,
                archetype,
                axes,
                themes,
                spa_entry,
                native_pid,
                run_name,
                dry_run,
                include_filmstrip,
            } => gui_diff::run_gui_diff(
                &root,
                &gui_diff::GuiDiffOptions {
                    components,
                    archetype,
                    axes,
                    themes,
                    spa_entry,
                    native_pid,
                    run_name,
                    dry_run,
                    include_filmstrip,
                },
            ),
        };
    }

    let mut ran_any = false;
    let styles_dir = cli
        .styles_dir
        .unwrap_or_else(|| root.join("crates/registry/styles"));
    let registry_dir = cli
        .registry_dir
        .unwrap_or_else(|| root.join("crates/registry"));

    if let Some(out_rs) = cli.emit_style_tables {
        let summary = flat_emitter::emit_style_tables(&styles_dir, &out_rs, true)?;
        println!(
            "Emitted {} sorted flat-utility style tables ({} rules) to {}.",
            summary.styles_emitted,
            summary.total_rules,
            summary.output_path.display()
        );
        ran_any = true;
    }

    if let Some(out_dir) = cli.emit_components {
        let primitive_crate = cli.primitive_crate.ok_or_else(|| {
            anyhow::anyhow!("--primitive-crate <ident> is required with --emit-components")
        })?;
        let exclude = parse_csv_set(cli.exclude.as_deref());
        let omit_primitive_props = parse_csv_set(cli.omit_primitive_props.as_deref());
        let internal_shims = parse_csv_set(cli.internal_shim.as_deref());
        let summary = flat_emitter::emit_components(&flat_emitter::ComponentEmitOptions {
            registry_dir: registry_dir.clone(),
            out_dir,
            primitive_crate,
            exclude,
            omit_primitive_props,
            internal_shims,
            lint: true,
        })?;
        println!(
            "Emitted {}/{} components ({} excluded) to {}.",
            summary.emitted_modules.len(),
            summary.total_registry_modules,
            summary.excluded_modules.len(),
            summary.output_dir.display()
        );
        ran_any = true;
    }

    if cli.lint_flat_utility && !ran_any {
        // Standalone flat-utility lint check across all 8 style sheets in memory.
        let tmp = std::env::temp_dir().join("xtask_flat_lint_styles.rs");
        let summary = flat_emitter::emit_style_tables(&styles_dir, &tmp, true)?;
        let _ = fs::remove_file(&tmp);
        println!(
            "Flat-utility lint passed across {} styles ({} rules).",
            summary.styles_emitted, summary.total_rules
        );
        ran_any = true;
    }

    if !ran_any {
        bail!(
            "no subcommand or emitter flag provided; run `xtask --help` for usage"
        );
    }

    Ok(())
}

fn run_audit_cli_parity(root: &Path, registry_out: &Path) -> Result<()> {
    // 1. `crates/cli/assets/shadcn.css` == `crates/registry/assets/shadcn.css` byte-for-byte.
    let registry_css_path = root.join("crates/registry/assets/shadcn.css");
    let cli_css_path = root.join("crates/cli/assets/shadcn.css");
    let registry_css = fs::read(&registry_css_path)
        .with_context(|| format!("failed to read {}", registry_css_path.display()))?;
    let cli_css = fs::read(&cli_css_path)
        .with_context(|| format!("failed to read {}", cli_css_path.display()))?;
    if registry_css.is_empty() || cli_css != registry_css {
        bail!(
            "{} drifted from {} — keep them byte-identical",
            cli_css_path.display(),
            registry_css_path.display()
        );
    }

    // 2. `crates/cli/assets/utils.rs` == `strip_cfg_test_items(crates/registry/src/utils.rs)`.
    let registry_utils_path = root.join("crates/registry/src/utils.rs");
    let cli_utils_path = root.join("crates/cli/assets/utils.rs");
    let registry_utils_raw = fs::read_to_string(&registry_utils_path)
        .with_context(|| format!("failed to read {}", registry_utils_path.display()))?;
    let expected_utils = registry_compiler::strip_cfg_test_items(&registry_utils_raw)
        .context("failed to strip #[cfg(test)] from crates/registry/src/utils.rs")?;
    let cli_utils_raw = fs::read_to_string(&cli_utils_path)
        .with_context(|| format!("failed to read {}", cli_utils_path.display()))?;
    if cli_utils_raw.contains("#[cfg(test)]") || cli_utils_raw != expected_utils {
        bail!(
            "{} drifted from strip_cfg_test_items({}) — keep them byte-identical",
            cli_utils_path.display(),
            registry_utils_path.display()
        );
    }

    // 3. SSoT `DEFAULT_SITE_ORIGIN` parity across Worker, registry.json, docs, and Worker dep pins.
    let origin = shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN;
    let stale_url = "https://shadcn-dioxus.com";

    let preset_ts_path = root.join("site/worker/preset.ts");
    let preset_ts = fs::read_to_string(&preset_ts_path)
        .with_context(|| format!("failed to read {}", preset_ts_path.display()))?;
    let expected_origin_decl = format!("export const SITE_ORIGIN = \"{origin}\";");
    if !preset_ts.contains(&expected_origin_decl) || preset_ts.contains(stale_url) {
        bail!(
            "{} must declare `{expected_origin_decl}` and contain zero `{stale_url}` references",
            preset_ts_path.display()
        );
    }

    let workspace_toml_path = root.join("Cargo.toml");
    let workspace_toml = fs::read_to_string(&workspace_toml_path)
        .with_context(|| format!("failed to read {}", workspace_toml_path.display()))?;
    for dep_name in ["monoxus", "tw_merge"] {
        let prefix = format!("{dep_name} = \"");
        let version = workspace_toml
            .lines()
            .find_map(|line| {
                let rest = line.trim().strip_prefix(&prefix)?;
                let end = rest.find('"')?;
                Some(rest[..end].to_string())
            })
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "could not find `{dep_name} = \"...\"` in {}",
                    workspace_toml_path.display()
                )
            })?;
        let expected_pin = format!("\"{dep_name}@{version}\"");
        if !preset_ts.contains(&expected_pin) {
            bail!(
                "{} missing expected Worker dependency pin `{expected_pin}`",
                preset_ts_path.display()
            );
        }
    }

    let registry_json_path = root.join("crates/registry/registry.json");
    let registry_json_raw = fs::read_to_string(&registry_json_path)
        .with_context(|| format!("failed to read {}", registry_json_path.display()))?;
    let registry_json: serde_json::Value = serde_json::from_str(&registry_json_raw)
        .with_context(|| format!("failed to parse {}", registry_json_path.display()))?;
    if registry_json["$schema"].as_str() != Some(shadcn_dioxus_schema::urls::REGISTRY_SCHEMA_URL)
        || registry_json["homepage"].as_str() != Some(origin)
        || registry_json_raw.contains(stale_url)
    {
        bail!(
            "{} drifted from SSoT DEFAULT_SITE_ORIGIN `{origin}`",
            registry_json_path.display()
        );
    }

    let doc_checks: &[(&str, &str)] = &[
        (
            "site/content/docs/components-json.md",
            shadcn_dioxus_schema::urls::COMPONENTS_SCHEMA_URL,
        ),
        (
            "site/content/docs/rtl.md",
            shadcn_dioxus_schema::urls::COMPONENTS_SCHEMA_URL,
        ),
        (
            "site/content/docs/registry/registry-json.md",
            shadcn_dioxus_schema::urls::REGISTRY_SCHEMA_URL,
        ),
        (
            "site/content/docs/registry/registry-item-json.md",
            shadcn_dioxus_schema::urls::REGISTRY_ITEM_SCHEMA_URL,
        ),
    ];
    for (rel_path, expected_url) in doc_checks {
        let path = root.join(rel_path);
        let content = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        if !content.contains(expected_url) || content.contains(stale_url) {
            bail!(
                "{} must reference `{expected_url}` and contain zero `{stale_url}` references",
                path.display()
            );
        }
    }

    // 4. Compiled `site/public/r/` invariants (when present).
    let nova_dir = registry_out.join("styles/nova");
    let mut checked_nova_items = 0usize;
    if nova_dir.is_dir() {
        let utils_json: shadcn_dioxus_schema::RegistryItem = serde_json::from_str(
            &fs::read_to_string(nova_dir.join("utils.json"))
                .context("failed to read styles/nova/utils.json")?,
        )?;
        let utils_content = utils_json
            .files
            .as_deref()
            .and_then(|f| f.first())
            .and_then(|f| f.content.as_deref())
            .unwrap_or("");
        if !utils_content.contains("twm-marker-shield-")
            || utils_content.contains("cn-marker-shield-")
        {
            bail!("styles/nova/utils.json must retain `twm-marker-shield-` and omit `cn-marker-shield-`");
        }

        let toast_json: shadcn_dioxus_schema::RegistryItem = serde_json::from_str(
            &fs::read_to_string(nova_dir.join("toast.json"))
                .context("failed to read styles/nova/toast.json")?,
        )?;
        let leaked_toast_deps: Vec<&str> = toast_json
            .registry_dependencies
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(String::as_str)
            .filter(|dep| {
                matches!(
                    *dep,
                    "date-field" | "slider" | "sonner" | "time-field" | "time-range-field"
                )
            })
            .collect();
        if !leaked_toast_deps.is_empty() {
            bail!(
                "styles/nova/toast.json leaked test-only registryDependencies: {:?}",
                leaked_toast_deps
            );
        }

        for wasm_item_name in ["sidebar", "use-mobile"] {
            let item: shadcn_dioxus_schema::RegistryItem = serde_json::from_str(
                &fs::read_to_string(nova_dir.join(format!("{wasm_item_name}.json")))
                    .with_context(|| format!("failed to read styles/nova/{wasm_item_name}.json"))?,
            )?;
            let has_wasm_web_sys = item
                .cargo_dependencies
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .any(|dep| {
                    dep.name == "web-sys"
                        && dep
                            .target
                            .as_deref()
                            .is_some_and(|t| t.contains("wasm32"))
                        && !dep.features.is_empty()
                });
            if !has_wasm_web_sys {
                bail!(
                    "styles/nova/{wasm_item_name}.json must emit wasm32 `cargoDependencies` for `web-sys` with features"
                );
            }
        }

        for entry in fs::read_dir(&nova_dir)
            .with_context(|| format!("failed to read {}", nova_dir.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if matches!(file_name, "registry.json" | "index.json") {
                continue;
            }
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("failed to read {}", path.display()))?;
            let item: shadcn_dioxus_schema::RegistryItem = serde_json::from_str(&raw)
                .with_context(|| format!("failed to parse {}", path.display()))?;
            for file in item.files.as_deref().unwrap_or(&[]) {
                if let Some(content) = &file.content
                    && content.contains("#[cfg(test)]")
                {
                    bail!(
                        "emitted registry item `{}` (`{}`) contains #[cfg(test)]",
                        item.name,
                        file.path
                    );
                }
            }
            checked_nova_items += 1;
        }
    }

    println!(
        "CLI parity audit passed: shadcn.css & utils.rs byte-identical, SSoT URL `{origin}` & Worker dep pins synced, {checked_nova_items} compiled nova items verified."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_shadcn_css_matches_registry_shadcn_css_byte_for_byte() {
        let root = workspace_root();
        let registry_css_path = root.join("crates/registry/assets/shadcn.css");
        let cli_css_path = root.join("crates/cli/assets/shadcn.css");

        let registry_bytes = fs::read(&registry_css_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", registry_css_path.display()));
        let cli_bytes = fs::read(&cli_css_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", cli_css_path.display()));

        assert!(
            !registry_bytes.is_empty(),
            "{} must not be empty",
            registry_css_path.display()
        );
        assert_eq!(
            cli_bytes,
            registry_bytes,
            "{} drifted from {} — keep them byte-identical",
            cli_css_path.display(),
            registry_css_path.display()
        );
    }

    #[test]
    fn cli_utils_rs_matches_stripped_registry_utils_rs_byte_for_byte() {
        let root = workspace_root();
        let registry_utils_path = root.join("crates/registry/src/utils.rs");
        let cli_utils_path = root.join("crates/cli/assets/utils.rs");

        let registry_raw = fs::read_to_string(&registry_utils_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", registry_utils_path.display()));
        let expected_stripped = registry_compiler::strip_cfg_test_items(&registry_raw)
            .unwrap_or_else(|e| panic!("failed to strip #[cfg(test)] from utils.rs: {e}"));
        let cli_raw = fs::read_to_string(&cli_utils_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", cli_utils_path.display()));

        assert!(
            !expected_stripped.is_empty(),
            "stripped {} must not be empty",
            registry_utils_path.display()
        );
        assert!(
            !cli_raw.contains("#[cfg(test)]"),
            "{} must not contain #[cfg(test)]",
            cli_utils_path.display()
        );
        assert_eq!(
            cli_raw.as_bytes(),
            expected_stripped.as_bytes(),
            "{} drifted from strip_cfg_test_items({}) — keep them byte-identical",
            cli_utils_path.display(),
            registry_utils_path.display()
        );
    }

    #[test]
    fn ssot_site_origin_parity_across_worker_registry_and_docs() {
        let root = workspace_root();
        let origin = shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN;
        let stale_url = "https://shadcn-dioxus.com";

        let preset_ts_path = root.join("site/worker/preset.ts");
        let preset_ts = fs::read_to_string(&preset_ts_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", preset_ts_path.display()));
        let expected_origin_decl = format!("export const SITE_ORIGIN = \"{origin}\";");
        assert!(
            preset_ts.contains(&expected_origin_decl),
            "{} must declare `{expected_origin_decl}`",
            preset_ts_path.display()
        );
        assert!(
            !preset_ts.contains(stale_url),
            "{} must not contain stale origin `{stale_url}`",
            preset_ts_path.display()
        );

        let registry_json_path = root.join("crates/registry/registry.json");
        let registry_json_raw = fs::read_to_string(&registry_json_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", registry_json_path.display()));
        let registry_json: serde_json::Value = serde_json::from_str(&registry_json_raw)
            .unwrap_or_else(|e| panic!("failed to parse {}: {e}", registry_json_path.display()));
        assert_eq!(
            registry_json["$schema"].as_str(),
            Some(shadcn_dioxus_schema::urls::REGISTRY_SCHEMA_URL),
            "{} $schema drifted from REGISTRY_SCHEMA_URL",
            registry_json_path.display()
        );
        assert_eq!(
            registry_json["homepage"].as_str(),
            Some(origin),
            "{} homepage drifted from DEFAULT_SITE_ORIGIN",
            registry_json_path.display()
        );
        assert!(
            !registry_json_raw.contains(stale_url),
            "{} must not contain stale origin `{stale_url}`",
            registry_json_path.display()
        );

        let doc_checks: &[(&str, &str)] = &[
            (
                "site/content/docs/components-json.md",
                shadcn_dioxus_schema::urls::COMPONENTS_SCHEMA_URL,
            ),
            (
                "site/content/docs/rtl.md",
                shadcn_dioxus_schema::urls::COMPONENTS_SCHEMA_URL,
            ),
            (
                "site/content/docs/registry/registry-json.md",
                shadcn_dioxus_schema::urls::REGISTRY_SCHEMA_URL,
            ),
            (
                "site/content/docs/registry/registry-item-json.md",
                shadcn_dioxus_schema::urls::REGISTRY_ITEM_SCHEMA_URL,
            ),
        ];

        for (rel_path, expected_url) in doc_checks {
            let path = root.join(rel_path);
            let content = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
            assert!(
                content.contains(expected_url),
                "{} must reference SSoT URL `{expected_url}`",
                path.display()
            );
            assert!(
                !content.contains(stale_url),
                "{} must not contain stale origin `{stale_url}`",
                path.display()
            );
        }
    }

    #[test]
    fn worker_preset_dependency_pins_match_workspace_cargo_toml() {
        let root = workspace_root();
        let workspace_toml_path = root.join("Cargo.toml");
        let workspace_toml = fs::read_to_string(&workspace_toml_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", workspace_toml_path.display()));

        let extract_ws_dep_version = |crate_name: &str| -> String {
            let prefix = format!("{crate_name} = \"");
            workspace_toml
                .lines()
                .find_map(|line| {
                    let trimmed = line.trim();
                    let rest = trimmed.strip_prefix(&prefix)?;
                    let end = rest.find('"')?;
                    Some(rest[..end].to_string())
                })
                .unwrap_or_else(|| {
                    panic!(
                        "could not find `{crate_name} = \"...\"` in {}",
                        workspace_toml_path.display()
                    )
                })
        };

        let monoxus_ver = extract_ws_dep_version("monoxus");
        let tw_merge_ver = extract_ws_dep_version("tw_merge");

        let preset_ts_path = root.join("site/worker/preset.ts");
        let preset_ts = fs::read_to_string(&preset_ts_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", preset_ts_path.display()));

        let expected_deps =
            format!("dependencies: [\"monoxus@{monoxus_ver}\", \"tw_merge@{tw_merge_ver}\"],");
        assert!(
            preset_ts.contains(&expected_deps),
            "{} buildRegistryBase must pin `{expected_deps}` matching workspace Cargo.toml",
            preset_ts_path.display()
        );
    }
}
