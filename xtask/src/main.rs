#![forbid(unsafe_code)]

mod builder;
mod dep_extractor;
mod style_compiler;
mod themes_colors;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "xtask",
    version,
    about = "Workspace registry compiler and 8-style .cn-* expander for shadcn-dioxus."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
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
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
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

    match cli.command {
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
            let styles_dir = styles_dir.unwrap_or_else(|| root.join("crates/registry/styles"));
            run_audit_styles(&styles_dir)
        }
    }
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
