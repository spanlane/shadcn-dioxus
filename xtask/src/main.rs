#![forbid(unsafe_code)]

mod builder;
mod dep_extractor;
mod docs_parity;
mod flat_emitter;
mod flat_lint;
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
    /// Audit `site/content/components/*.md` previews against upstream `reference/shadcn-ui` Base UI `.mdx` docs.
    AuditDocsParity {
        /// Directory containing local component docs (defaults to `<workspace>/site/content/components`).
        #[arg(long)]
        site_docs_dir: Option<PathBuf>,
        /// Directory containing upstream Base UI docs (defaults to `<workspace>/../reference/shadcn-ui/apps/v4/content/docs/components/base`).
        #[arg(long)]
        reference_docs_dir: Option<PathBuf>,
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
            } => {
                let site_docs_dir =
                    site_docs_dir.unwrap_or_else(|| root.join("site/content/components"));
                let reference_docs_dir = reference_docs_dir.unwrap_or_else(|| {
                    root.join("../reference/shadcn-ui/apps/v4/content/docs/components/base")
                });
                let summary = docs_parity::run_audit_docs_parity(
                    &site_docs_dir,
                    &reference_docs_dir,
                )?;
                println!(
                    "Docs parity audit passed: {} shared ({} strict 1:1, {} allowlisted), {} local-only, {} deferred reference-only.",
                    summary.shared_pages,
                    summary.strict_identical_pages,
                    summary.allowlisted_pages,
                    summary.local_only_pages,
                    summary.reference_only_pages,
                );
                Ok(())
            }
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
}
