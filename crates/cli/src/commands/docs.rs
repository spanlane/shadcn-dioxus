use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use shadcn_dioxus_schema::is_safe_target;

use crate::cli::DocsArgs;
use crate::commands::resolve_cwd;
use crate::config::load_config_or_shadow;
use crate::fetcher::RegistryClient;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DocsJsonOutput {
    component: String,
    title: Option<String>,
    description: Option<String>,
    sections: Vec<String>,
    source: String,
    markdown: String,
}

/// Executes `shadcn-dioxus docs <component>`.
pub fn run(args: DocsArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let component = args.component.trim();
    validate_component_name(component, &cwd)?;

    let (markdown, source) = load_docs_markdown(&cwd, component, &args)?;

    if args.json {
        let (title, description, sections) = parse_markdown_metadata(&markdown);
        let output = DocsJsonOutput {
            component: component.to_string(),
            title,
            description,
            sections,
            source,
            markdown,
        };
        let json =
            serde_json::to_string_pretty(&output).context("failed to serialize docs output")?;
        println!("{json}");
        return Ok(());
    }

    // Default and `--raw` both print the markdown content directly.
    let _ = args.raw;
    print!("{markdown}");
    if !markdown.ends_with('\n') {
        println!();
    }

    Ok(())
}

fn validate_component_name(component: &str, cwd: &Path) -> Result<()> {
    if component.is_empty() {
        bail!("component name cannot be empty");
    }
    if component.contains('/') || component.contains('\\') || component.contains("..") {
        bail!("unsafe component name rejected: `{component}`");
    }
    let cwd_str = cwd.to_string_lossy();
    let md_name = format!("{component}.md");
    if !is_safe_target(component, &cwd_str) || !is_safe_target(&md_name, &cwd_str) {
        bail!("unsafe component name rejected: `{component}`");
    }
    Ok(())
}

fn load_docs_markdown(cwd: &Path, component: &str, args: &DocsArgs) -> Result<(String, String)> {
    let filename = format!("{component}.md");

    // 1. Explicit `--source <dir>`.
    if let Some(source_dir) = &args.source {
        let resolved_dir = if source_dir.is_absolute() {
            source_dir.clone()
        } else {
            cwd.join(source_dir)
        };
        let candidates = [
            resolved_dir.join(&filename),
            resolved_dir.join("components").join(&filename),
            resolved_dir.join("docs/components").join(&filename),
        ];
        for candidate in &candidates {
            if candidate.is_file() {
                let md = fs::read_to_string(candidate).with_context(|| {
                    format!("failed to read documentation file {}", candidate.display())
                })?;
                return Ok((md, candidate.display().to_string()));
            }
        }
        bail!(
            "documentation for `{component}` not found under `{}`",
            resolved_dir.display()
        );
    }

    // 2. Local workspace docs fallback (`cwd/site/public/docs/components/<component>.md`).
    let local_site_doc: PathBuf = cwd
        .join("site/public/docs/components")
        .join(&filename);
    if local_site_doc.is_file() {
        let md = fs::read_to_string(&local_site_doc).with_context(|| {
            format!(
                "failed to read local documentation file {}",
                local_site_doc.display()
            )
        })?;
        return Ok((md, local_site_doc.display().to_string()));
    }

    // 3. Remote fetch from `{base_url}/docs/components/{component}.md`.
    let base = args.base_url.trim_end_matches('/');
    let url = format!("{base}/docs/components/{component}.md");
    let mut headers = BTreeMap::new();
    headers.insert(
        "Accept".to_string(),
        "text/markdown, text/plain;q=0.9, */*;q=0.1".to_string(),
    );

    let (config, _) = load_config_or_shadow(cwd)?;
    let mut client = RegistryClient::new(cwd, config, None, args.proxy.clone());
    let md = client
        .fetch_text(&url, &headers)
        .with_context(|| format!("failed to fetch docs for `{component}` from `{url}`"))?;
    Ok((md, url))
}

fn parse_markdown_metadata(markdown: &str) -> (Option<String>, Option<String>, Vec<String>) {
    let mut title: Option<String> = None;
    let mut description: Option<String> = None;
    let mut sections: Vec<String> = Vec::new();

    let mut lines = markdown.lines().peekable();

    // Parse optional YAML frontmatter (`---` ... `---`).
    if lines.peek().is_some_and(|line| line.trim() == "---") {
        lines.next();
        for line in lines.by_ref() {
            if line.trim() == "---" {
                break;
            }
            if let Some((key, val)) = line.split_once(':') {
                let k = key.trim();
                let v = strip_yaml_quotes(val.trim());
                if !v.is_empty() {
                    match k {
                        "title" if title.is_none() => title = Some(v),
                        "description" if description.is_none() => description = Some(v),
                        _ => {}
                    }
                }
            }
        }
    }

    let mut in_code_fence = false;
    let mut saw_title = title.is_some();

    for line in lines {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if in_code_fence {
            continue;
        }

        if let Some(h1) = trimmed.strip_prefix("# ") {
            if title.is_none() {
                let heading = h1.trim();
                if !heading.is_empty() {
                    title = Some(heading.to_string());
                }
            }
            saw_title = true;
            continue;
        }

        if let Some(h2) = trimmed.strip_prefix("## ") {
            let heading = h2.trim();
            if !heading.is_empty() {
                sections.push(heading.to_string());
            }
            continue;
        }

        if let Some(h3) = trimmed.strip_prefix("### ") {
            let heading = h3.trim();
            if !heading.is_empty() {
                sections.push(heading.to_string());
            }
            continue;
        }

        if description.is_none() && saw_title && !trimmed.is_empty() {
            if let Some(quoted) = trimmed.strip_prefix('>') {
                let text = quoted.trim();
                if !text.is_empty() {
                    description = Some(text.to_string());
                    continue;
                }
            } else if !trimmed.starts_with('#')
                && !trimmed.starts_with('-')
                && !trimmed.starts_with('*')
            {
                description = Some(trimmed.to_string());
            }
        }
    }

    (title, description, sections)
}

fn strip_yaml_quotes(raw: &str) -> String {
    if raw.len() >= 2
        && ((raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\'')))
    {
        raw[1..raw.len() - 1].to_string()
    } else {
        raw.to_string()
    }
}
