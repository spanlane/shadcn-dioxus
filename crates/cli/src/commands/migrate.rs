use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use shadcn_dioxus_schema::{ICON_LIBRARIES, base_color_names, find_theme, is_safe_target};

use crate::cli::MigrateArgs;
use crate::commands::resolve_cwd;
use crate::config::{ResolvedPaths, load_config, save_config};
use crate::transform_icons::{is_supported_icon_library, transform_icons_module};
use crate::transform_rtl::transform_rtl_source_with_prefix;
use crate::transformers::{TransformContext, transform_rust_source};
use crate::updaters::update_css::upsert_block_declarations;

const MANUAL_RTL_REVIEW_FILES: &[&str] = &[
    "sidebar.rs",
    "pagination.rs",
    "calendar.rs",
    "range_calendar.rs",
];

/// Executes `shadcn-dioxus migrate <icons|base-color|rtl>`.
pub fn run(args: MigrateArgs) -> Result<()> {
    if args.list {
        if !args.silent {
            println!("Available migrations:");
            println!(
                "  icons        Migrate icon library ({})",
                ICON_LIBRARIES.join(", ")
            );
            println!("  base-color   Migrate Tailwind CSS base color palette variables");
            println!("  rtl          Convert physical Tailwind classes to logical RTL classes");
        }
        return Ok(());
    }

    match args.migration.as_deref() {
        Some("icons") => run_migrate_icons(&args),
        Some("base-color") => run_migrate_base_color(&args),
        Some("rtl") => run_migrate_rtl(&args),
        Some(other) => bail!(
            "unknown migration `{other}`. Run `shadcn-dioxus migrate --list` to see available migrations."
        ),
        None => bail!(
            "missing migration name. Run `shadcn-dioxus migrate --list` to see available migrations."
        ),
    }
}

fn run_migrate_icons(args: &MigrateArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let mut config = load_config(&cwd)?;
    let paths = ResolvedPaths::from_config(&cwd, &config);

    let from = args
        .from
        .as_deref()
        .or(config.icon_library.as_deref())
        .unwrap_or("lucide")
        .trim()
        .to_string();
    let to = args
        .to
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "missing target icon library; pass --to <{}>",
                ICON_LIBRARIES.join("|")
            )
        })?
        .to_string();

    if !is_supported_icon_library(&from) {
        bail!(
            "unsupported source icon library `{from}`; expected one of: {}",
            ICON_LIBRARIES.join(", ")
        );
    }
    if !is_supported_icon_library(&to) {
        bail!(
            "unsupported target icon library `{to}`; expected one of: {}",
            ICON_LIBRARIES.join(", ")
        );
    }
    if from == to {
        bail!("source and target icon libraries are identical (`{to}`)");
    }

    let target_path = resolve_safe_target_path(&cwd, args.path.as_deref(), &paths.icons)?;
    if !target_path.is_file() {
        bail!("icons module not found at {}", target_path.display());
    }

    let existing = fs::read_to_string(&target_path)
        .with_context(|| format!("failed to read icons module {}", target_path.display()))?;
    let mut transformed = transform_icons_module(&existing, &to)?;
    if config
        .tailwind
        .prefix
        .as_deref()
        .map(|p| p.trim().trim_end_matches(':'))
        .is_some_and(|p| !p.is_empty())
    {
        let mut prefix_cfg = config.clone();
        prefix_cfg.icon_library = Some(to.clone());
        let ctx = TransformContext::new(prefix_cfg, "");
        transformed = transform_rust_source(&transformed, &ctx)?;
    }
    let changed = transformed != existing;

    if !args.dry_run {
        if changed {
            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create directory {}", parent.display())
                })?;
            }
            fs::write(&target_path, &transformed)
                .with_context(|| format!("failed to write {}", target_path.display()))?;
        }
        if args.path.is_none() {
            config.icon_library = Some(to.clone());
            save_config(&cwd, &config)?;
        }
    }

    if !args.silent {
        let mode = if args.dry_run { " (dry-run)" } else { "" };
        println!(
            "Migrated icons from `{from}` to `{to}`{mode}: {}",
            target_path.display()
        );
    }

    Ok(())
}

fn run_migrate_base_color(args: &MigrateArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let mut config = load_config(&cwd)?;

    if !config.tailwind.css_variables {
        bail!("base-color migration requires `tailwind.cssVariables: true` in components.json");
    }

    let paths = ResolvedPaths::from_config(&cwd, &config);
    let cwd_str = cwd.to_string_lossy();
    if !is_safe_target(&config.tailwind.css, &cwd_str)
        || !is_safe_target(&paths.tailwind_css.to_string_lossy(), &cwd_str)
    {
        bail!(
            "refusing to modify CSS outside project root: `{}`",
            config.tailwind.css
        );
    }
    if !paths.tailwind_css.is_file() {
        bail!("CSS file not found at {}", paths.tailwind_css.display());
    }

    let from_raw = args
        .from
        .as_deref()
        .unwrap_or(&config.tailwind.base_color)
        .trim();
    let from = if from_raw == "gray" {
        "neutral".to_string()
    } else {
        from_raw.to_string()
    };
    let to = args
        .to
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "missing target base color; pass --to <{}>",
                base_color_names().join("|")
            )
        })?;

    if !base_color_names().contains(&from.as_str()) {
        bail!(
            "unsupported source base color `{from}`; expected one of: {}",
            base_color_names().join(", ")
        );
    }
    if !base_color_names().contains(&to) {
        bail!(
            "unsupported target base color `{to}`; expected one of: {}",
            base_color_names().join(", ")
        );
    }
    if from == to {
        bail!("source and target base colors are identical (`{to}`)");
    }

    let from_theme = find_theme(&from)
        .ok_or_else(|| anyhow::anyhow!("base color definition not found for `{from}`"))?;
    let to_theme = find_theme(to)
        .ok_or_else(|| anyhow::anyhow!("base color definition not found for `{to}`"))?;

    let css_content = fs::read_to_string(&paths.tailwind_css)
        .with_context(|| format!("failed to read CSS file {}", paths.tailwind_css.display()))?;

    let root_vars = parse_css_block_vars(&css_content, ":root");
    let dark_vars = parse_css_block_vars(&css_content, ".dark");

    let mut light_updates: BTreeMap<String, String> = BTreeMap::new();
    let mut dark_updates: BTreeMap<String, String> = BTreeMap::new();
    let mut skipped_custom: Vec<String> = Vec::new();
    let mut skipped_missing: Vec<String> = Vec::new();

    collect_palette_updates(
        ":root",
        from_theme.light,
        to_theme.light,
        &root_vars,
        &mut light_updates,
        &mut skipped_custom,
        &mut skipped_missing,
    );
    collect_palette_updates(
        ".dark",
        from_theme.dark,
        to_theme.dark,
        &dark_vars,
        &mut dark_updates,
        &mut skipped_custom,
        &mut skipped_missing,
    );

    let normalize_block_vars = |raw: &BTreeMap<String, String>| -> BTreeMap<String, String> {
        raw.iter()
            .map(|(k, v)| {
                let name = if k.starts_with("--") {
                    k.clone()
                } else {
                    format!("--{k}")
                };
                (name, v.clone())
            })
            .collect()
    };

    let updated_count = light_updates.len() + dark_updates.len();
    let mut updated_css = css_content.clone();
    if !light_updates.is_empty() {
        let light_decls = normalize_block_vars(&light_updates);
        updated_css = upsert_block_declarations(&updated_css, ":root", &light_decls, true);
    }
    if !dark_updates.is_empty() {
        let dark_decls = normalize_block_vars(&dark_updates);
        updated_css = upsert_block_declarations(&updated_css, ".dark", &dark_decls, true);
    }

    if updated_css != css_content && !args.dry_run {
        fs::write(&paths.tailwind_css, &updated_css).with_context(|| {
            format!("failed to write CSS file {}", paths.tailwind_css.display())
        })?;
    }

    if !args.dry_run {
        config.tailwind.base_color = to.to_string();
        save_config(&cwd, &config)?;
    }

    if !args.silent {
        let mode = if args.dry_run { " (dry-run)" } else { "" };
        println!(
            "Migrated base-color from `{from}` to `{to}`{mode}: {updated_count} token(s) updated in {}",
            paths.tailwind_css.display()
        );
        if !skipped_custom.is_empty() {
            println!(
                "Warning: skipped {} customized token(s): {}",
                skipped_custom.len(),
                skipped_custom.join(", ")
            );
        }
        if !skipped_missing.is_empty() {
            println!(
                "Note: {} token(s) not present in CSS and left unchanged.",
                skipped_missing.len()
            );
        }
    }

    Ok(())
}

fn run_migrate_rtl(args: &MigrateArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let mut config = load_config(&cwd)?;
    let paths = ResolvedPaths::from_config(&cwd, &config);

    let target = resolve_safe_target_path(&cwd, args.path.as_deref(), &paths.ui)?;
    let mut rs_files: Vec<PathBuf> = Vec::new();
    if target.is_file() {
        if target.extension().and_then(|e| e.to_str()) == Some("rs") {
            rs_files.push(target);
        }
    } else if target.is_dir() {
        collect_rs_files(&target, &mut rs_files)?;
        rs_files.sort();
    } else if args.path.is_some() {
        bail!("migration target path not found: {}", target.display());
    }

    let mut changed_files: Vec<PathBuf> = Vec::new();
    let mut manual_review: Vec<String> = Vec::new();

    for file_path in rs_files {
        let content = fs::read_to_string(&file_path)
            .with_context(|| format!("failed to read {}", file_path.display()))?;
        let transformed =
            transform_rtl_source_with_prefix(&content, config.tailwind.prefix.as_deref())
                .with_context(|| {
                    format!("failed to apply RTL transform to {}", file_path.display())
                })?;
        if transformed != content {
            if !args.dry_run {
                fs::write(&file_path, &transformed)
                    .with_context(|| format!("failed to write {}", file_path.display()))?;
            }
            if let Some(file_name) = file_path.file_name().and_then(|n| n.to_str()) {
                if MANUAL_RTL_REVIEW_FILES.contains(&file_name) {
                    manual_review.push(file_name.to_string());
                }
            }
            changed_files.push(file_path);
        }
    }

    if !args.dry_run && !config.rtl {
        config.rtl = true;
        save_config(&cwd, &config)?;
    }

    if !args.silent {
        let mode = if args.dry_run { " (dry-run)" } else { "" };
        println!(
            "Migrated RTL classes{mode}: {} file(s) updated",
            changed_files.len()
        );
        for f in &changed_files {
            println!("  updated: {}", f.display());
        }
        if !manual_review.is_empty() {
            manual_review.sort();
            manual_review.dedup();
            println!(
                "Warning: manual RTL review recommended for: {}",
                manual_review.join(", ")
            );
        }
    }

    Ok(())
}

fn resolve_safe_target_path(
    cwd: &Path,
    override_path: Option<&Path>,
    default_path: &Path,
) -> Result<PathBuf> {
    let cwd_str = cwd.to_string_lossy();
    let candidate = match override_path {
        Some(raw) => {
            if !is_safe_target(&raw.to_string_lossy(), &cwd_str) {
                bail!("unsafe target path rejected: `{}`", raw.display());
            }
            if raw.is_absolute() {
                raw.to_path_buf()
            } else {
                cwd.join(raw)
            }
        }
        None => default_path.to_path_buf(),
    };

    if !is_safe_target(&candidate.to_string_lossy(), &cwd_str) {
        bail!(
            "refusing to access path outside project root: `{}`",
            candidate.display()
        );
    }

    Ok(candidate)
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(dir)
        .with_context(|| format!("failed to read directory {}", dir.display()))?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn collect_palette_updates(
    scope: &str,
    from_entries: &[(&str, &str)],
    to_entries: &[(&str, &str)],
    current_vars: &BTreeMap<String, String>,
    updates: &mut BTreeMap<String, String>,
    skipped_custom: &mut Vec<String>,
    skipped_missing: &mut Vec<String>,
) {
    let to_map: BTreeMap<&str, &str> = to_entries.iter().copied().collect();

    for &(key, from_val) in from_entries {
        let Some(&to_val) = to_map.get(key) else {
            continue;
        };
        if normalize_css_value(from_val) == normalize_css_value(to_val) {
            continue;
        }
        let css_key = format!("--{key}");
        match current_vars.get(&css_key) {
            Some(cur) if normalize_css_value(cur) == normalize_css_value(from_val) => {
                updates.insert(key.to_string(), to_val.to_string());
            }
            Some(_) => {
                skipped_custom.push(format!("{scope} {css_key}"));
            }
            None => {
                skipped_missing.push(format!("{scope} {css_key}"));
            }
        }
    }
}

fn normalize_css_value(val: &str) -> String {
    val.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_css_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            if i + 1 < bytes.len() {
                i += 2;
            }
            continue;
        }
        let ch = input[i..].chars().next().expect("valid char boundary");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn parse_css_block_vars(css: &str, target_selector: &str) -> BTreeMap<String, String> {
    let clean = strip_css_comments(css);
    let bytes = clean.as_bytes();
    let mut vars = BTreeMap::new();
    let mut i = 0;
    let mut stmt_start = 0;
    let mut depth: usize = 0;
    let mut matched_body_start: Option<usize> = None;

    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                if depth == 0 {
                    let selector = clean[stmt_start..i].trim();
                    if selector == target_selector {
                        matched_body_start = Some(i + 1);
                    }
                }
                depth += 1;
                i += 1;
            }
            b'}' => {
                if depth == 1 {
                    if let Some(body_start) = matched_body_start.take() {
                        let body = &clean[body_start..i];
                        for decl in body.split(';') {
                            let decl = decl.trim();
                            if decl.is_empty() {
                                continue;
                            }
                            if let Some((name, val)) = decl.split_once(':') {
                                let name = name.trim();
                                if name.starts_with("--") {
                                    vars.insert(name.to_string(), normalize_css_value(val));
                                }
                            }
                        }
                    }
                    stmt_start = i + 1;
                }
                depth = depth.saturating_sub(1);
                i += 1;
            }
            b';' if depth == 0 => {
                stmt_start = i + 1;
                i += 1;
            }
            _ => {
                let ch = clean[i..].chars().next().expect("valid char boundary");
                i += ch.len_utf8();
            }
        }
    }

    vars
}
