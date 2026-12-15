#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

const SITE_ORIGIN: &str = shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN;

struct TocEntryData {
    id: String,
    text: String,
    level: u8,
}

struct CodeTabData {
    value: String,
    label: String,
    blocks: Vec<ParsedBlock>,
}

enum ParsedBlock {
    Html(String),
    Paragraph(String),
    Heading {
        level: u8,
        id: String,
        html: String,
    },
    CodeBlock {
        lang: String,
        title: Option<String>,
        show_line_numbers: bool,
        collapsible: bool,
        raw: String,
        highlighted: String,
    },
    CodeTabs {
        tabs: Vec<CodeTabData>,
    },
    StepHeading {
        id: String,
        html: String,
    },
    ComponentPreview {
        name: String,
        description: String,
        align: String,
        hide_code: bool,
        chrome_less_on_mobile: bool,
        caption: Option<String>,
        preview_class: Option<String>,
        class: Option<String>,
        direction: String,
        preview_type: String,
    },
    ComponentSource {
        name: String,
        src: Option<String>,
        title: String,
        collapsible: bool,
        language: String,
        max_lines: Option<usize>,
        class: Option<String>,
    },
    Callout {
        kind: String,
        title: Option<String>,
        class: Option<String>,
        icon: Option<String>,
        blocks: Vec<ParsedBlock>,
    },
    Steps {
        class: Option<String>,
        blocks: Vec<ParsedBlock>,
    },
}

struct CompiledDoc {
    slug: String,
    path: String,
    title: String,
    description: String,
    section: String,
    order: u32,
    doc_url: Option<String>,
    api_url: Option<String>,
    blocks: Vec<ParsedBlock>,
    toc: Vec<TocEntryData>,
    public_md: String,
    fallback_md: String,
    keywords: String,
    is_component: bool,
}

struct SourceBundle {
    raw: String,
    highlighted: String,
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=content");
    println!("cargo:rerun-if-changed=src/charts");
    println!("cargo:rerun-if-changed=src/demos");
    println!("cargo:rerun-if-changed=../Cargo.toml");
    println!("cargo:rerun-if-changed=../src");
    println!("cargo:rerun-if-changed=../crates/registry/src");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let content_dir = manifest_dir.join("content");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let public_dir = manifest_dir.join("public");
    let tailwind_css = manifest_dir.join("assets").join("tailwind.css");

    if !tailwind_css.exists() {
        if let Some(parent) = tailwind_css.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(&tailwind_css, "/* placeholder until dx builds tailwind */\n")
            .expect("write placeholder assets/tailwind.css");
    }

    let styles_dir = manifest_dir.join("assets").join("styles");
    for style_name in [
        "vega", "nova", "maia", "lyra", "mira", "sera", "luma", "rhea",
    ] {
        let style_css = styles_dir.join(format!("style-{style_name}.css"));
        if !style_css.exists() {
            let _ = fs::create_dir_all(&styles_dir);
            fs::write(
                &style_css,
                format!("/* placeholder until scripts/build_styles.sh builds style-{style_name}.css */\n"),
            )
            .unwrap_or_else(|e| panic!("write placeholder {}: {e}", style_css.display()));
        }
    }

    let demos = scan_demos(&manifest_dir);
    let chart_sources = scan_chart_sources(&manifest_dir);
    let component_sources = scan_component_sources(&manifest_dir);
    let block_sources = scan_block_sources(&manifest_dir);
    let mut file_sources: BTreeMap<String, SourceBundle> = BTreeMap::new();

    let mut md_files = Vec::new();
    collect_markdown_files(&content_dir, &mut md_files);
    md_files.sort();

    let mut docs = Vec::new();
    for path in md_files {
        println!("cargo:rerun-if-changed={}", path.display());
        let rel = path
            .strip_prefix(&content_dir)
            .expect("content file under content/");
        let Some((slug, url_path, default_section, is_component)) = derive_doc_identity(rel) else {
            continue;
        };

        let raw_file = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let fm = parse_frontmatter(&raw_file, &path);
        let title = if fm.title.is_empty() {
            title_from_slug(&slug)
        } else {
            fm.title
        };
        let description = fm.description;
        let section = if is_component {
            "Components".to_string()
        } else if fm.section.is_empty() {
            default_section
        } else {
            fm.section
        };
        let order = fm.order.unwrap_or(100);
        let doc_url = fm.doc_url;
        let api_url = fm.api_url;

        let effective_body: std::borrow::Cow<'_, str> =
            if let Some(ref url) = api_url && !has_manual_api_reference_heading(fm.body) {
                let label = fm.api_label.unwrap_or("Docs");
                std::borrow::Cow::Owned(format!(
                    "{}\n\n## API Reference\n\nSee the [{label}]({url}) documentation for more information.\n",
                    fm.body.trim_end()
                ))
            } else {
                std::borrow::Cow::Borrowed(fm.body)
            };

        let mut slug_counts: HashMap<String, usize> = HashMap::new();
        let mut toc: Vec<TocEntryData> = Vec::new();
        let mut heading_keywords: Vec<String> = Vec::new();

        let blocks = parse_blocks(
            &effective_body,
            &mut slug_counts,
            &mut toc,
            &mut heading_keywords,
        );
        collect_block_file_sources(&blocks, &manifest_dir, &mut file_sources);

        let mut keywords = format!("{title} {description}");
        if !heading_keywords.is_empty() {
            keywords.push(' ');
            keywords.push_str(&heading_keywords.join(" "));
        }

        let expanded_body = expand_clean_markdown(
            &effective_body,
            &demos,
            &component_sources,
            &file_sources,
            true,
        );
        let public_md = if description.is_empty() {
            format!("# {title}\n\n{}\n", expanded_body.trim())
        } else {
            format!("# {title}\n\n> {description}\n\n{}\n", expanded_body.trim())
        };

        let compact_body = expand_clean_markdown(
            &effective_body,
            &demos,
            &component_sources,
            &file_sources,
            false,
        );
        let fallback_md = if description.is_empty() {
            format!("# {title}\n\n{}\n", compact_body.trim())
        } else {
            format!("# {title}\n\n> {description}\n\n{}\n", compact_body.trim())
        };

        docs.push(CompiledDoc {
            slug,
            path: url_path,
            title,
            description,
            section,
            order,
            doc_url,
            api_url,
            blocks,
            toc,
            public_md,
            fallback_md,
            keywords,
            is_component,
        });
    }

    docs.sort_by(|a, b| {
        section_rank(&a.section)
            .cmp(&section_rank(&b.section))
            .then_with(|| a.section.cmp(&b.section))
            .then_with(|| {
                if a.is_component && b.is_component {
                    a.title
                        .to_ascii_lowercase()
                        .cmp(&b.title.to_ascii_lowercase())
                } else {
                    a.order.cmp(&b.order)
                }
            })
            .then_with(|| a.slug.cmp(&b.slug))
    });

    let version = read_parent_crate_version(&manifest_dir);
    let components_index_md = build_components_index_markdown(&docs);
    write_docs_gen(
        &out_dir.join("docs_gen.rs"),
        &version,
        &components_index_md,
        &docs,
        &demos,
        &chart_sources,
        &component_sources,
        &file_sources,
        &block_sources,
    );
    write_public_outputs(&public_dir, &docs, &components_index_md);
}

fn section_rank(section: &str) -> u8 {
    match section {
        "Get Started" => 0,
        "Installation" => 1,
        "Dark Mode" => 2,
        "Components" => 3,
        "Registry" => 4,
        _ => 5,
    }
}

fn derive_doc_identity(rel: &Path) -> Option<(String, String, String, bool)> {
    let rel_str = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/");

    if let Some(rest) = rel_str.strip_prefix("docs/") {
        let stem = rest.strip_suffix(".md")?;
        let slug = if let Some(prefix) = stem.strip_suffix("/index") {
            prefix.to_string()
        } else {
            stem.to_string()
        };
        if slug.is_empty() {
            return None;
        }
        let default_section = if slug == "installation" || slug.starts_with("installation/") {
            "Installation".to_string()
        } else if slug == "dark-mode" || slug.starts_with("dark-mode/") {
            "Dark Mode".to_string()
        } else if slug == "registry" || slug.starts_with("registry/") {
            "Registry".to_string()
        } else {
            "Get Started".to_string()
        };
        let path = format!("/docs/{slug}");
        Some((slug, path, default_section, false))
    } else if let Some(rest) = rel_str.strip_prefix("components/") {
        let stem = rest.strip_suffix(".md")?;
        if stem.is_empty() || stem == "index" {
            return None;
        }
        let slug = format!("components/{stem}");
        let path = format!("/docs/components/{stem}");
        Some((slug, path, "Components".to_string(), true))
    } else {
        None
    }
}

fn title_from_slug(slug: &str) -> String {
    let last = slug.rsplit('/').next().unwrap_or(slug);
    last.split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn collect_markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    println!("cargo:rerun-if-changed={}", dir.display());
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_markdown_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            out.push(path);
        }
    }
}

fn demo_key_from_rel_path(rel: &Path) -> Option<String> {
    if rel.extension().and_then(|e| e.to_str()) != Some("rs") {
        return None;
    }
    let stem = rel.file_stem().and_then(|s| s.to_str())?;
    if stem == "mod" {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    if let Some(parent) = rel.parent() {
        for comp in parent.components() {
            let s = comp.as_os_str().to_string_lossy();
            if !s.is_empty() && s != "." {
                parts.push(s.replace('_', "-"));
            }
        }
    }
    parts.push(stem.replace('_', "-"));
    Some(parts.join("-"))
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_rust_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn scan_demos(manifest_dir: &Path) -> BTreeMap<String, SourceBundle> {
    let mut map = BTreeMap::new();
    let demos_dir = manifest_dir.join("src").join("demos");
    if !demos_dir.is_dir() {
        return map;
    }
    let mut files = Vec::new();
    collect_rust_files(&demos_dir, &mut files);
    files.sort();
    for path in files {
        let Ok(rel) = path.strip_prefix(&demos_dir) else {
            continue;
        };
        let Some(name) = demo_key_from_rel_path(rel) else {
            continue;
        };
        println!("cargo:rerun-if-changed={}", path.display());
        if let Ok(raw) = fs::read_to_string(&path) {
            let highlighted = highlight_code_lines("rust", &raw, &HashSet::new());
            if map
                .insert(name.clone(), SourceBundle { raw, highlighted })
                .is_some()
            {
                panic!(
                    "duplicate demo key `{name}` produced by {} (remove legacy flat file when migrating to directory layout)",
                    path.display()
                );
            }
        }
    }
    map
}

fn scan_chart_sources(manifest_dir: &Path) -> BTreeMap<String, SourceBundle> {
    let mut map = BTreeMap::new();
    let charts_dir = manifest_dir.join("src").join("charts");
    if !charts_dir.is_dir() {
        return map;
    }
    let mut files = Vec::new();
    collect_rust_files(&charts_dir, &mut files);
    files.sort();
    for path in files {
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if stem == "mod" {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
        if let Ok(raw) = fs::read_to_string(&path) {
            let name = stem.replace('_', "-");
            let highlighted = highlight_code_lines("rust", &raw, &HashSet::new());
            if map
                .insert(name.clone(), SourceBundle { raw, highlighted })
                .is_some()
            {
                panic!(
                    "duplicate chart key `{name}` produced by {}",
                    path.display()
                );
            }
        }
    }
    map
}

fn compile_manual_component_source(
    raw: &str,
    style_map: &registry_compiler::StyleMap,
    path: &Path,
) -> String {
    let stripped = registry_compiler::strip_cfg_test_items(raw).unwrap_or_else(|err| {
        panic!(
            "failed to strip #[cfg(test)] from {}: {err}",
            path.display()
        )
    });
    let rewritten = registry_compiler::rewrite_registry_imports(&stripped).unwrap_or_else(|err| {
        panic!(
            "failed to rewrite registry imports in {}: {err}",
            path.display()
        )
    });
    let expanded =
        registry_compiler::expand_rust_source(&rewritten, style_map).unwrap_or_else(|err| {
            panic!(
                "failed to expand Nova .cn-* styles in {}: {err}",
                path.display()
            )
        });
    registry_compiler::strip_manual_cn_markers(&expanded).unwrap_or_else(|err| {
        panic!(
            "failed to strip manual cn-* markers in {}: {err}",
            path.display()
        )
    })
}

fn scan_component_sources(manifest_dir: &Path) -> BTreeMap<String, SourceBundle> {
    let mut map = BTreeMap::new();

    let nova_css_path = manifest_dir.join("../crates/registry/styles/style-nova.css");
    println!("cargo:rerun-if-changed={}", nova_css_path.display());
    let nova_css = fs::read_to_string(&nova_css_path).unwrap_or_else(|err| {
        panic!(
            "failed to read Nova style CSS at {}: {err}",
            nova_css_path.display()
        )
    });
    let nova_style_map = registry_compiler::parse_style_css("nova", &nova_css)
        .unwrap_or_else(|err| panic!("failed to parse Nova style CSS: {err}"));

    // 1. Registry core helpers (utils, icons)
    let registry_src = manifest_dir.join("../crates/registry/src");
    for helper in ["utils", "icons"] {
        let path = registry_src.join(format!("{helper}.rs"));
        if path.exists() {
            println!("cargo:rerun-if-changed={}", path.display());
            if let Ok(raw) = fs::read_to_string(&path) {
                let compiled = compile_manual_component_source(&raw, &nova_style_map, &path);
                let highlighted = highlight_code_lines("rust", &compiled, &HashSet::new());
                map.insert(
                    helper.to_string(),
                    SourceBundle {
                        raw: compiled,
                        highlighted,
                    },
                );
            }
        }
    }

    // 2. Registry hooks (../crates/registry/src/hooks/*.rs, e.g. use_mobile.rs -> "use-mobile")
    let registry_hooks = registry_src.join("hooks");
    if registry_hooks.is_dir() {
        let mut hook_files = Vec::new();
        collect_rust_files(&registry_hooks, &mut hook_files);
        hook_files.sort();
        for path in hook_files {
            let Ok(rel) = path.strip_prefix(&registry_hooks) else {
                continue;
            };
            let Some(name) = demo_key_from_rel_path(rel) else {
                continue;
            };
            println!("cargo:rerun-if-changed={}", path.display());
            if let Ok(raw) = fs::read_to_string(&path) {
                let compiled = compile_manual_component_source(&raw, &nova_style_map, &path);
                let highlighted = highlight_code_lines("rust", &compiled, &HashSet::new());
                map.insert(
                    name,
                    SourceBundle {
                        raw: compiled,
                        highlighted,
                    },
                );
            }
        }
    }

    // 3. Registry UI components (recursive ../crates/registry/src/ui/**/*.rs)
    let registry_ui = registry_src.join("ui");
    if registry_ui.is_dir() {
        let mut ui_files = Vec::new();
        collect_rust_files(&registry_ui, &mut ui_files);
        ui_files.sort();
        for path in ui_files {
            let Ok(rel) = path.strip_prefix(&registry_ui) else {
                continue;
            };
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if stem == "namespaces" {
                continue;
            }
            let name = if stem == "mod" {
                let parent_parts: Vec<String> = rel
                    .parent()
                    .into_iter()
                    .flat_map(|p| p.components())
                    .map(|c| c.as_os_str().to_string_lossy().replace('_', "-"))
                    .filter(|s| !s.is_empty() && s != ".")
                    .collect();
                if parent_parts.is_empty() {
                    continue;
                }
                parent_parts.join("-")
            } else {
                let Some(key) = demo_key_from_rel_path(rel) else {
                    continue;
                };
                key
            };
            println!("cargo:rerun-if-changed={}", path.display());
            if let Ok(raw) = fs::read_to_string(&path) {
                let compiled = compile_manual_component_source(&raw, &nova_style_map, &path);
                let highlighted = highlight_code_lines("rust", &compiled, &HashSet::new());
                map.insert(
                    name,
                    SourceBundle {
                        raw: compiled,
                        highlighted,
                    },
                );
            }
        }
    }

    map
}

fn resolve_allowlisted_src(manifest_dir: &Path, src: &str) -> Option<PathBuf> {
    let normalized = src.trim().trim_start_matches("./");
    if normalized.is_empty() || normalized.starts_with('/') || normalized.contains('\\') {
        return None;
    }
    let rel = Path::new(normalized);
    if rel
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_)))
    {
        return None;
    }

    if normalized.starts_with("crates/registry/src/") || normalized.starts_with("site/src/") {
        let candidate = manifest_dir.join("..").join(rel);
        if candidate.is_file() {
            return Some(candidate);
        }
        return None;
    }

    if normalized.starts_with("src/") {
        let site_candidate = manifest_dir.join(rel);
        if site_candidate.is_file() {
            return Some(site_candidate);
        }
        let reg_candidate = manifest_dir.join("../crates/registry").join(rel);
        if reg_candidate.is_file() {
            return Some(reg_candidate);
        }
    }

    None
}

fn collect_block_file_sources(
    blocks: &[ParsedBlock],
    manifest_dir: &Path,
    file_sources: &mut BTreeMap<String, SourceBundle>,
) {
    for block in blocks {
        match block {
            ParsedBlock::ComponentSource {
                src: Some(src_path),
                language,
                ..
            } => {
                if !file_sources.contains_key(src_path) {
                    if let Some(resolved) = resolve_allowlisted_src(manifest_dir, src_path) {
                        println!("cargo:rerun-if-changed={}", resolved.display());
                        if let Ok(raw) = fs::read_to_string(&resolved) {
                            let highlighted = highlight_code_lines(language, &raw, &HashSet::new());
                            file_sources.insert(src_path.clone(), SourceBundle { raw, highlighted });
                        }
                    }
                }
            }
            ParsedBlock::Steps { blocks, .. } | ParsedBlock::Callout { blocks, .. } => {
                collect_block_file_sources(blocks, manifest_dir, file_sources);
            }
            ParsedBlock::CodeTabs { tabs } => {
                for tab in tabs {
                    collect_block_file_sources(&tab.blocks, manifest_dir, file_sources);
                }
            }
            _ => {}
        }
    }
}

fn infer_language(explicit: Option<String>, title: &str, src: Option<&str>) -> String {
    if let Some(lang) = explicit {
        let trimmed = lang.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    let ext = Path::new(title.trim())
        .extension()
        .and_then(|e| e.to_str())
        .or_else(|| {
            src.and_then(|s| Path::new(s.trim()).extension().and_then(|e| e.to_str()))
        });
    match ext.map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("rs") => "rust",
        Some("css") => "css",
        Some("toml") => "toml",
        Some("json") => "json",
        Some("jsonc") => "jsonc",
        Some("sh") | Some("bash") => "bash",
        Some("zsh") => "zsh",
        Some("md") | Some("mdx") => "md",
        Some("diff") | Some("patch") => "diff",
        Some("html") => "html",
        Some("js") | Some("mjs") => "js",
        Some("ts") | Some("tsx") => "ts",
        Some("txt") => "text",
        _ => "rust",
    }
    .to_string()
}

fn scan_block_sources(manifest_dir: &Path) -> BTreeMap<String, SourceBundle> {
    let mut map = BTreeMap::new();
    let blocks_dir = manifest_dir.join("../crates/registry/src/blocks");
    if !blocks_dir.is_dir() {
        return map;
    }
    println!("cargo:rerun-if-changed={}", blocks_dir.display());
    let Ok(entries) = fs::read_dir(&blocks_dir) else {
        return map;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if stem == "mod" {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
        if let Ok(raw) = fs::read_to_string(&path) {
            let name = stem.replace('_', "-");
            let highlighted = highlight_code_lines("rust", &raw, &HashSet::new());
            map.insert(name, SourceBundle { raw, highlighted });
        }
    }
    map
}

struct Frontmatter<'a> {
    title: String,
    description: String,
    section: String,
    order: Option<u32>,
    doc_url: Option<String>,
    api_url: Option<String>,
    api_label: Option<&'static str>,
    body: &'a str,
}

fn expand_doc_link(raw: &str, path: &Path) -> (String, &'static str) {
    let value = unquote_yaml(raw);
    if let Some(rest) = value.strip_prefix("monoxus:") {
        let (slug, frag) = match rest.split_once('#') {
            Some((s, f)) => (s, Some(f)),
            None => (rest, None),
        };
        let valid_slug = !slug.is_empty()
            && slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !valid_slug {
            panic!(
                "invalid `monoxus:` link slug `{value}` in {}: expected lowercase alphanumeric/hyphen slug",
                path.display()
            );
        }
        let origin = shadcn_dioxus_schema::DEFAULT_MONOXUS_DOCS_ORIGIN;
        let url = match frag {
            Some(fragment) => {
                if fragment.is_empty() || fragment.chars().any(char::is_whitespace) {
                    panic!(
                        "invalid `monoxus:` link fragment `{value}` in {}",
                        path.display()
                    );
                }
                format!("{origin}/docs/components/{slug}#{fragment}")
            }
            None => format!("{origin}/docs/components/{slug}"),
        };
        return (url, "Monoxus");
    }
    if value.starts_with("https://") || value.starts_with("http://") {
        return (value, "Docs");
    }
    panic!(
        "unsupported frontmatter link `{value}` in {}: expected `monoxus:<slug>[#<frag>]` or `https://...`",
        path.display()
    );
}

fn has_manual_api_reference_heading(body: &str) -> bool {
    let mut in_fence: Option<char> = None;
    for line in body.lines() {
        let trimmed = line.trim_start();
        if let Some(fence_ch) = in_fence {
            if trimmed.starts_with(&fence_ch.to_string().repeat(3)) {
                in_fence = None;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            in_fence = Some('`');
            continue;
        }
        if trimmed.starts_with("~~~") {
            in_fence = Some('~');
            continue;
        }
        if trimmed.trim_end() == "## API Reference" {
            return true;
        }
    }
    false
}

fn parse_frontmatter<'a>(input: &'a str, path: &Path) -> Frontmatter<'a> {
    let trimmed = input.trim_start_matches('\u{feff}');
    let rest = trimmed
        .strip_prefix("---\n")
        .or_else(|| trimmed.strip_prefix("---\r\n"));
    if let Some(rest) = rest {
        let end = rest
            .find("\n---\n")
            .map(|i| (i, 5))
            .or_else(|| rest.find("\r\n---\r\n").map(|i| (i, 7)))
            .or_else(|| {
                rest.strip_suffix("\n---")
                    .map(|prefix| (prefix.len(), 4))
            });
        if let Some((end_idx, delim_len)) = end {
            let fm = &rest[..end_idx];
            let body = if end_idx + delim_len <= rest.len() {
                &rest[end_idx + delim_len..]
            } else {
                ""
            };
            let mut title = String::new();
            let mut description = String::new();
            let mut section = String::new();
            let mut order = None;
            let mut doc_url = None;
            let mut api_url = None;
            let mut api_label = None;
            let mut in_links = false;
            for raw_line in fm.lines() {
                let is_indented = raw_line.starts_with(' ') || raw_line.starts_with('\t');
                let line = raw_line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if is_indented && in_links {
                    if let Some(val) = line.strip_prefix("doc:") {
                        let (url, _label) = expand_doc_link(val, path);
                        doc_url = Some(url);
                    } else if let Some(val) = line.strip_prefix("api:") {
                        let (url, label) = expand_doc_link(val, path);
                        api_url = Some(url);
                        api_label = Some(label);
                    }
                    continue;
                }
                in_links = false;
                if line == "links:" {
                    in_links = true;
                } else if let Some(val) = line.strip_prefix("title:") {
                    title = unquote_yaml(val);
                } else if let Some(val) = line.strip_prefix("description:") {
                    description = unquote_yaml(val);
                } else if let Some(val) = line.strip_prefix("section:") {
                    section = unquote_yaml(val);
                } else if let Some(val) = line.strip_prefix("order:") {
                    order = val.trim().parse::<u32>().ok();
                }
            }
            return Frontmatter {
                title,
                description,
                section,
                order,
                doc_url,
                api_url,
                api_label,
                body,
            };
        }
    }
    Frontmatter {
        title: String::new(),
        description: String::new(),
        section: String::new(),
        order: None,
        doc_url: None,
        api_url: None,
        api_label: None,
        body: input,
    }
}

fn unquote_yaml(val: &str) -> String {
    let v = val.trim();
    if (v.starts_with('"') && v.ends_with('"') && v.len() >= 2)
        || (v.starts_with('\'') && v.ends_with('\'') && v.len() >= 2)
    {
        v[1..v.len() - 1].to_string()
    } else {
        v.to_string()
    }
}

fn fence_delimiter(trimmed_start: &str) -> Option<(char, usize)> {
    let first = trimmed_start.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let count = trimmed_start.chars().take_while(|&c| c == first).count();
    if count >= 3 {
        Some((first, count))
    } else {
        None
    }
}

fn update_fence_state(line: &str, in_fence: &mut Option<(char, usize)>) {
    let trimmed = line.trim_start();
    match *in_fence {
        None => {
            if let Some((ch, count)) = fence_delimiter(trimmed) {
                // Backtick info strings cannot contain backticks in CommonMark
                let rest = &trimmed[count..];
                if ch == '~' || !rest.contains('`') {
                    *in_fence = Some((ch, count));
                }
            }
        }
        Some((ch, count)) => {
            if let Some((close_ch, close_count)) = fence_delimiter(trimmed) {
                if close_ch == ch && close_count >= count && trimmed[close_count..].trim().is_empty()
                {
                    *in_fence = None;
                }
            }
        }
    }
}

fn parse_tag_attr(tag: &str, attr: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    for quote in [b'"', b'\''] {
        let needle = format!("{attr}={}", quote as char);
        let mut search_from = 0;
        while let Some(pos) = tag[search_from..].find(&needle) {
            let abs = search_from + pos;
            let boundary_ok = abs == 0
                || bytes[abs - 1].is_ascii_whitespace()
                || bytes[abs - 1] == b'<';
            if boundary_ok {
                let start = abs + needle.len();
                if let Some(end_rel) = tag[start..].find(quote as char) {
                    return Some(tag[start..start + end_rel].to_string());
                }
                return None;
            }
            search_from = abs + 1;
        }
    }
    None
}

fn parse_usize_attr(tag: &str, attr: &str) -> Option<usize> {
    if let Some(val) = parse_tag_attr(tag, attr) {
        return val.trim().parse::<usize>().ok();
    }
    let needle = format!("{attr}={{");
    let bytes = tag.as_bytes();
    let mut search_from = 0;
    while let Some(pos) = tag[search_from..].find(&needle) {
        let abs = search_from + pos;
        let boundary_ok = abs == 0
            || bytes[abs - 1].is_ascii_whitespace()
            || bytes[abs - 1] == b'<';
        if boundary_ok {
            let start = abs + needle.len();
            if let Some(end_rel) = tag[start..].find('}') {
                return tag[start..start + end_rel].trim().parse::<usize>().ok();
            }
            return None;
        }
        search_from = abs + 1;
    }
    None
}

fn parse_bool_attr(tag: &str, attr: &str) -> Option<bool> {
    if let Some(val) = parse_tag_attr(tag, attr) {
        return match val.trim() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        };
    }
    let braced_true = format!("{attr}={{true}}");
    let braced_false = format!("{attr}={{false}}");
    if tag.contains(&braced_true) {
        return Some(true);
    }
    if tag.contains(&braced_false) {
        return Some(false);
    }
    let bytes = tag.as_bytes();
    let mut search_from = 0;
    while let Some(pos) = tag[search_from..].find(attr) {
        let abs = search_from + pos;
        let end = abs + attr.len();
        let before_ok = abs > 0 && bytes[abs - 1].is_ascii_whitespace();
        let after_ok = end == bytes.len()
            || bytes[end].is_ascii_whitespace()
            || bytes[end] == b'/'
            || bytes[end] == b'>';
        if before_ok && after_ok {
            return Some(true);
        }
        search_from = abs + 1;
    }
    None
}

fn starts_with_tag(trimmed: &str, tag_name: &str) -> bool {
    let prefix = format!("<{tag_name}");
    if let Some(rest) = trimmed.strip_prefix(&prefix) {
        rest.is_empty()
            || rest.starts_with(char::is_whitespace)
            || rest.starts_with('>')
            || rest.starts_with('/')
    } else {
        false
    }
}

struct OpenTag {
    tag: String,
    self_closing: bool,
    remainder: String,
    next_line: usize,
}

/// Quote- and brace-aware single- or multi-line opening/self-closing JSX tag collector.
/// Safely handles `>` inside quoted attribute values such as `previewClassName="[&>div]:max-w-xs"`.
fn collect_open_tag(lines: &[&str], start: usize, tag_name: &str) -> Option<OpenTag> {
    let first = lines[start].trim();
    if !starts_with_tag(first, tag_name) {
        return None;
    }

    let mut combined = String::new();
    let mut in_quote: Option<char> = None;
    let mut brace_depth: usize = 0;

    let mut j = start;
    while j < lines.len() {
        let cur = if j == start { first } else { lines[j].trim() };
        if j > start {
            combined.push(' ');
        }
        let mut prev_ch: Option<char> = None;
        for (byte_idx, ch) in cur.char_indices() {
            match in_quote {
                Some(q) => {
                    combined.push(ch);
                    if ch == q && prev_ch != Some('\\') {
                        in_quote = None;
                    }
                }
                None => {
                    if ch == '"' || ch == '\'' {
                        in_quote = Some(ch);
                        combined.push(ch);
                    } else if ch == '{' {
                        brace_depth += 1;
                        combined.push(ch);
                    } else if ch == '}' {
                        brace_depth = brace_depth.saturating_sub(1);
                        combined.push(ch);
                    } else if ch == '>' && brace_depth == 0 {
                        let self_closing = combined.trim_end().ends_with('/');
                        combined.push('>');
                        let remainder = cur[byte_idx + 1..].to_string();
                        return Some(OpenTag {
                            tag: combined,
                            self_closing,
                            remainder,
                            next_line: j + 1,
                        });
                    } else {
                        combined.push(ch);
                    }
                }
            }
            prev_ch = Some(ch);
        }
        j += 1;
    }
    None
}

fn collect_self_closing_tag(
    lines: &[&str],
    start: usize,
    tag_name: &str,
) -> Option<(String, usize)> {
    let open = collect_open_tag(lines, start, tag_name)?;
    if open.self_closing && open.remainder.trim().is_empty() {
        Some((open.tag, open.next_line))
    } else {
        None
    }
}

struct FenceMeta {
    lang: String,
    title: Option<String>,
    show_line_numbers: bool,
    collapsible: bool,
    highlighted_lines: HashSet<usize>,
    highlighted_chars: Vec<String>,
}

fn parse_fence_info(info: &str) -> FenceMeta {
    let trimmed = info.trim();
    let mut title = None;
    let mut working = trimmed.to_string();

    // Extract title="..." first so words/slashes inside title do not match flags or /pattern/.
    if let Some(pos) = working.find("title=\"") {
        let boundary_ok = pos == 0 || working.as_bytes()[pos - 1].is_ascii_whitespace();
        if boundary_ok {
            let val_start = pos + "title=\"".len();
            if let Some(end_rel) = working[val_start..].find('"') {
                title = Some(working[val_start..val_start + end_rel].to_string());
                let full_end = val_start + end_rel + 1;
                working.replace_range(pos..full_end, " ");
            }
        }
    }

    // Extract {1,3-5} line highlight specifications.
    let mut highlighted_lines = HashSet::new();
    while let Some(open) = working.find('{') {
        if let Some(close_rel) = working[open + 1..].find('}') {
            let close = open + 1 + close_rel;
            let spec = &working[open + 1..close];
            for part in spec.split(',') {
                let p = part.trim();
                if p.is_empty() {
                    continue;
                }
                if let Some((a, b)) = p.split_once('-') {
                    if let (Ok(start), Ok(end)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>()) {
                        if start > 0 && start <= end {
                            for n in start..=end {
                                highlighted_lines.insert(n);
                            }
                        }
                    }
                } else if let Ok(n) = p.parse::<usize>() {
                    if n > 0 {
                        highlighted_lines.insert(n);
                    }
                }
            }
            working.replace_range(open..=close, " ");
        } else {
            break;
        }
    }

    // Extract /pattern/ inline character highlight specifications (supports spaces inside /.../).
    let mut highlighted_chars = Vec::new();
    loop {
        let bytes = working.as_bytes();
        let mut found: Option<(usize, usize, String)> = None;
        let mut idx = 0;
        while idx < bytes.len() {
            if bytes[idx] == b'/' && (idx == 0 || bytes[idx - 1].is_ascii_whitespace()) {
                let mut end = idx + 1;
                let mut pattern = String::new();
                while end < bytes.len() {
                    if bytes[end] == b'\\' && end + 1 < bytes.len() && bytes[end + 1] == b'/' {
                        pattern.push('/');
                        end += 2;
                        continue;
                    }
                    if bytes[end] == b'/'
                        && (end + 1 == bytes.len() || bytes[end + 1].is_ascii_whitespace())
                    {
                        if !pattern.is_empty() {
                            found = Some((idx, end, pattern));
                        }
                        break;
                    }
                    let ch = working[end..].chars().next().unwrap();
                    pattern.push(ch);
                    end += ch.len_utf8();
                }
                if found.is_some() {
                    break;
                }
            }
            idx += 1;
        }
        if let Some((start, end, pat)) = found {
            highlighted_chars.push(pat);
            working.replace_range(start..=end, " ");
        } else {
            break;
        }
    }

    let mut lang = String::new();
    let mut show_line_numbers = false;
    let mut collapsible = false;

    for (idx, token) in working.split_whitespace().enumerate() {
        if token == "showLineNumbers" {
            show_line_numbers = true;
        } else if token == "collapsible" {
            collapsible = true;
        } else if idx == 0 && !token.contains('=') {
            lang = token.to_string();
        }
    }

    FenceMeta {
        lang,
        title,
        show_line_numbers,
        collapsible,
        highlighted_lines,
        highlighted_chars,
    }
}

fn allocate_slug(slug_counts: &mut HashMap<String, usize>, base: String) -> String {
    let count = slug_counts.entry(base.clone()).or_insert(0);
    *count += 1;
    if *count == 1 {
        base
    } else {
        format!("{base}-{count}")
    }
}

fn format_heading_anchor(id: &str, inner_html: &str) -> String {
    let escaped_id = html_escape(id);
    format!(
        r##"<a class="group no-underline" href="#{escaped_id}"><span class="underline-offset-4 group-hover:underline">{inner_html}</span><span aria-hidden="true" class="ml-2 text-muted-foreground opacity-0 group-hover:opacity-100">#</span></a>"##
    )
}

fn compile_inline_markdown(text: &str) -> (String, String) {
    let options = Options::ENABLE_STRIKETHROUGH;
    let parser = Parser::new_ext(text.trim(), options);
    let mut plain = String::new();
    let mut events = Vec::new();
    for event in parser {
        match &event {
            Event::Start(Tag::Paragraph) | Event::End(TagEnd::Paragraph) => continue,
            Event::Text(t) | Event::Code(t) => plain.push_str(t),
            Event::SoftBreak | Event::HardBreak => plain.push(' '),
            _ => {}
        }
        events.push(event);
    }
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events.into_iter());
    (plain.trim().to_string(), html)
}

fn flush_md_buffer(
    md_buf: &mut String,
    blocks: &mut Vec<ParsedBlock>,
    slug_counts: &mut HashMap<String, usize>,
    toc: &mut Vec<TocEntryData>,
    heading_keywords: &mut Vec<String>,
) {
    if md_buf.trim().is_empty() {
        md_buf.clear();
        return;
    }
    let compiled = compile_markdown_segment_blocks(md_buf, slug_counts, toc, heading_keywords);
    blocks.extend(compiled);
    md_buf.clear();
}

fn parse_blocks(
    body: &str,
    slug_counts: &mut HashMap<String, usize>,
    toc: &mut Vec<TocEntryData>,
    heading_keywords: &mut Vec<String>,
) -> Vec<ParsedBlock> {
    parse_blocks_inner(body, false, slug_counts, toc, heading_keywords)
}

fn parse_blocks_inner(
    body: &str,
    in_steps: bool,
    slug_counts: &mut HashMap<String, usize>,
    toc: &mut Vec<TocEntryData>,
    heading_keywords: &mut Vec<String>,
) -> Vec<ParsedBlock> {
    let lines: Vec<&str> = body.lines().collect();
    let mut blocks = Vec::new();
    let mut md_buf = String::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        let leading_spaces = line.len() - line.trim_start_matches(' ').len();

        // 0. Fenced code block -> lift directly into ParsedBlock::CodeBlock
        if leading_spaces <= 3 {
            let trimmed_start = line.trim_start();
            if let Some((ch, count)) = fence_delimiter(trimmed_start) {
                let info = &trimmed_start[count..];
                if ch == '~' || !info.contains('`') {
                    flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
                    let meta = parse_fence_info(info);
                    i += 1;
                    let mut code_lines = Vec::new();
                    while i < lines.len() {
                        let cur = lines[i];
                        let cur_trimmed = cur.trim_start();
                        if let Some((close_ch, close_count)) = fence_delimiter(cur_trimmed) {
                            if close_ch == ch
                                && close_count >= count
                                && cur_trimmed[close_count..].trim().is_empty()
                            {
                                i += 1;
                                break;
                            }
                        }
                        code_lines.push(cur);
                        i += 1;
                    }
                    let raw = code_lines.join("\n");
                    let highlighted = highlight_code_lines_with_chars(
                        &meta.lang,
                        &raw,
                        &meta.highlighted_lines,
                        &meta.highlighted_chars,
                    );
                    blocks.push(ParsedBlock::CodeBlock {
                        lang: meta.lang,
                        title: meta.title,
                        show_line_numbers: meta.show_line_numbers,
                        collapsible: meta.collapsible,
                        raw,
                        highlighted,
                    });
                    continue;
                }
            }
        }

        // Inside <Steps>: lift <Step>...</Step> (single- or multi-line open tag) and ### ... into ParsedBlock::StepHeading
        if in_steps {
            if let Some(open) = collect_open_tag(&lines, i, "Step") {
                if !open.self_closing {
                    flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
                    let after_open = open.remainder;
                    let mut step_text = String::new();
                    if let Some(close_pos) = after_open.find("</Step>") {
                        step_text.push_str(&after_open[..close_pos]);
                        i = open.next_line;
                    } else {
                        if !after_open.trim().is_empty() {
                            step_text.push_str(after_open.trim());
                            step_text.push(' ');
                        }
                        i = open.next_line;
                        while i < lines.len() {
                            let cur = lines[i];
                            if let Some(close_pos) = cur.find("</Step>") {
                                step_text.push_str(&cur[..close_pos]);
                                i += 1;
                                break;
                            }
                            step_text.push_str(cur.trim());
                            step_text.push(' ');
                            i += 1;
                        }
                    }
                    let (plain, inner_html) = compile_inline_markdown(&step_text);
                    let id = allocate_slug(slug_counts, slugify(&plain));
                    let html = format_heading_anchor(&id, &inner_html);
                    blocks.push(ParsedBlock::StepHeading { id, html });
                    continue;
                }
            }

            if let Some(rest) = trimmed.strip_prefix("### ") {
                flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
                let heading_src = rest.trim().trim_end_matches('#').trim();
                let (plain, inner_html) = compile_inline_markdown(heading_src);
                let id = allocate_slug(slug_counts, slugify(&plain));
                heading_keywords.push(plain.clone());
                toc.push(TocEntryData {
                    id: id.clone(),
                    text: plain,
                    level: 3,
                });
                let html = format_heading_anchor(&id, &inner_html);
                blocks.push(ParsedBlock::StepHeading { id, html });
                i += 1;
                continue;
            }
        }

        // 1. Self-closing <ComponentPreview ... /> (single-line or multi-line)
        if let Some((tag, next_i)) = collect_self_closing_tag(&lines, i, "ComponentPreview") {
            flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
            let name = parse_tag_attr(&tag, "name").unwrap_or_default();
            let description = parse_tag_attr(&tag, "description").unwrap_or_default();
            let align = parse_tag_attr(&tag, "align").unwrap_or_else(|| "center".to_string());
            let hide_code = parse_bool_attr(&tag, "hideCode")
                .or_else(|| parse_bool_attr(&tag, "hide_code"))
                .unwrap_or(false);
            let chrome_less_on_mobile = parse_bool_attr(&tag, "chromeLessOnMobile")
                .or_else(|| parse_bool_attr(&tag, "chrome_less_on_mobile"))
                .unwrap_or(false);
            let caption = parse_tag_attr(&tag, "caption");
            let preview_class = parse_tag_attr(&tag, "previewClassName")
                .or_else(|| parse_tag_attr(&tag, "preview_class"));
            let class = parse_tag_attr(&tag, "className")
                .or_else(|| parse_tag_attr(&tag, "class"));
            let direction = match parse_tag_attr(&tag, "direction")
                .as_deref()
                .map(str::trim)
            {
                Some("rtl") => "rtl".to_string(),
                _ => "ltr".to_string(),
            };
            let preview_type = match parse_tag_attr(&tag, "type")
                .or_else(|| parse_tag_attr(&tag, "preview_type"))
                .as_deref()
                .map(str::trim)
            {
                Some("block") => "block".to_string(),
                Some("component") => "component".to_string(),
                _ => "example".to_string(),
            };
            blocks.push(ParsedBlock::ComponentPreview {
                name,
                description,
                align,
                hide_code,
                chrome_less_on_mobile,
                caption,
                preview_class,
                class,
                direction,
                preview_type,
            });
            i = next_i;
            continue;
        }

        // 2. Self-closing <ComponentSource ... /> (single-line or multi-line)
        if let Some((tag, next_i)) = collect_self_closing_tag(&lines, i, "ComponentSource") {
            flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
            let name = parse_tag_attr(&tag, "name").unwrap_or_default();
            let src = parse_tag_attr(&tag, "src").filter(|s| !s.trim().is_empty());
            let title = parse_tag_attr(&tag, "title").unwrap_or_default();
            let collapsible = parse_bool_attr(&tag, "collapsible").unwrap_or(true);
            let language = infer_language(
                parse_tag_attr(&tag, "language"),
                &title,
                src.as_deref(),
            );
            let max_lines = parse_usize_attr(&tag, "maxLines")
                .or_else(|| parse_usize_attr(&tag, "max_lines"));
            let class = parse_tag_attr(&tag, "className")
                .or_else(|| parse_tag_attr(&tag, "class"));
            blocks.push(ParsedBlock::ComponentSource {
                name,
                src,
                title,
                collapsible,
                language,
                max_lines,
                class,
            });
            i = next_i;
            continue;
        }

        // 3. <Callout ...>...</Callout> (single- or multi-line open tag, recursive body)
        if let Some(open) = collect_open_tag(&lines, i, "Callout") {
            if !open.self_closing {
                flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
                let kind = parse_tag_attr(&open.tag, "variant")
                    .or_else(|| parse_tag_attr(&open.tag, "type"))
                    .or_else(|| parse_tag_attr(&open.tag, "kind"))
                    .unwrap_or_else(|| "note".to_string());
                let title = parse_tag_attr(&open.tag, "title");
                let class = parse_tag_attr(&open.tag, "className")
                    .or_else(|| parse_tag_attr(&open.tag, "class"));
                let icon = parse_tag_attr(&open.tag, "icon");
                let after_open = open.remainder;

                let mut inner = String::new();
                if let Some(close_pos) = after_open.find("</Callout>") {
                    inner.push_str(&after_open[..close_pos]);
                    i = open.next_line;
                } else {
                    if !after_open.is_empty() {
                        inner.push_str(&after_open);
                        inner.push('\n');
                    }
                    i = open.next_line;
                    let mut inner_fence: Option<(char, usize)> = None;
                    let mut depth = 1usize;
                    while i < lines.len() {
                        let cur = lines[i];
                        let cur_trimmed = cur.trim();
                        if inner_fence.is_none() {
                            if starts_with_tag(cur_trimmed, "Callout")
                                && !cur_trimmed.ends_with("/>")
                            {
                                depth += 1;
                            } else if let Some(close_pos) = cur.find("</Callout>") {
                                depth -= 1;
                                if depth == 0 {
                                    let before = &cur[..close_pos];
                                    if !before.trim().is_empty() {
                                        inner.push_str(before);
                                        inner.push('\n');
                                    }
                                    i += 1;
                                    break;
                                }
                            }
                        }
                        update_fence_state(cur, &mut inner_fence);
                        inner.push_str(cur);
                        inner.push('\n');
                        i += 1;
                    }
                }

                let mut dummy_counts = HashMap::new();
                let mut dummy_toc = Vec::new();
                let mut dummy_kw = Vec::new();
                let inner_blocks = parse_blocks_inner(
                    &inner,
                    false,
                    &mut dummy_counts,
                    &mut dummy_toc,
                    &mut dummy_kw,
                );
                blocks.push(ParsedBlock::Callout {
                    kind,
                    title,
                    class,
                    icon,
                    blocks: inner_blocks,
                });
                continue;
            }
        }

        // 4. <CodeTabs ...>...</CodeTabs>
        if let Some(open) = collect_open_tag(&lines, i, "CodeTabs") {
            if !open.self_closing {
                flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
                let mut inner = String::new();
                if !open.remainder.trim().is_empty() {
                    inner.push_str(&open.remainder);
                    inner.push('\n');
                }
                i = open.next_line;
                let mut inner_fence: Option<(char, usize)> = None;
                let mut depth = 1usize;
                while i < lines.len() {
                    let cur = lines[i];
                    let cur_trimmed = cur.trim();
                    if inner_fence.is_none() {
                        if cur_trimmed == "<CodeTabs>" || cur_trimmed.starts_with("<CodeTabs ") {
                            depth += 1;
                        } else if cur_trimmed == "</CodeTabs>" {
                            depth -= 1;
                            if depth == 0 {
                                i += 1;
                                break;
                            }
                        }
                    }
                    update_fence_state(cur, &mut inner_fence);
                    inner.push_str(cur);
                    inner.push('\n');
                    i += 1;
                }
                let tabs = parse_code_tabs(&inner, slug_counts, toc, heading_keywords);
                blocks.push(ParsedBlock::CodeTabs { tabs });
                continue;
            }
        }

        // 5. <Steps ...>...</Steps> (single- or multi-line open tag, preserves className/class)
        if let Some(open) = collect_open_tag(&lines, i, "Steps") {
            if !open.self_closing {
                flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
                let class = parse_tag_attr(&open.tag, "className")
                    .or_else(|| parse_tag_attr(&open.tag, "class"));
                let mut inner = String::new();
                if !open.remainder.trim().is_empty() {
                    inner.push_str(&open.remainder);
                    inner.push('\n');
                }
                i = open.next_line;
                let mut inner_fence: Option<(char, usize)> = None;
                let mut depth = 1usize;
                while i < lines.len() {
                    let cur = lines[i];
                    let cur_trimmed = cur.trim();
                    if inner_fence.is_none() {
                        if cur_trimmed == "<Steps>" || cur_trimmed.starts_with("<Steps ") {
                            depth += 1;
                        } else if cur_trimmed == "</Steps>" {
                            depth -= 1;
                            if depth == 0 {
                                i += 1;
                                break;
                            }
                        }
                    }
                    update_fence_state(cur, &mut inner_fence);
                    inner.push_str(cur);
                    inner.push('\n');
                    i += 1;
                }
                let inner_blocks =
                    parse_blocks_inner(&inner, true, slug_counts, toc, heading_keywords);
                blocks.push(ParsedBlock::Steps {
                    class,
                    blocks: inner_blocks,
                });
                continue;
            }
        }

        md_buf.push_str(line);
        md_buf.push('\n');
        i += 1;
    }

    flush_md_buffer(&mut md_buf, &mut blocks, slug_counts, toc, heading_keywords);
    blocks
}

fn parse_code_tabs(
    inner: &str,
    slug_counts: &mut HashMap<String, usize>,
    toc: &mut Vec<TocEntryData>,
    heading_keywords: &mut Vec<String>,
) -> Vec<CodeTabData> {
    let lines: Vec<&str> = inner.lines().collect();
    let mut labels: HashMap<String, String> = HashMap::new();
    let mut tabs: Vec<CodeTabData> = Vec::new();
    let mut in_fence: Option<(char, usize)> = None;
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if in_fence.is_some() {
            update_fence_state(line, &mut in_fence);
            i += 1;
            continue;
        }
        if fence_delimiter(line.trim_start()).is_some() {
            update_fence_state(line, &mut in_fence);
            i += 1;
            continue;
        }

        // Collect all <TabsTrigger value="...">Label</TabsTrigger> (single- or multi-line)
        if trimmed.contains("<TabsTrigger") {
            let mut cursor = trimmed;
            let mut matched_inline = false;
            while let Some(start_pos) = cursor.find("<TabsTrigger") {
                let slice = &cursor[start_pos..];
                if let Some(open_end) = slice.find('>') {
                    let open_tag = &slice[..=open_end];
                    let after = &slice[open_end + 1..];
                    if let Some(close_pos) = after.find("</TabsTrigger>") {
                        if let Some(val) = parse_tag_attr(open_tag, "value") {
                            let label = after[..close_pos].trim().to_string();
                            labels.insert(val, label);
                        }
                        cursor = &after[close_pos + "</TabsTrigger>".len()..];
                        matched_inline = true;
                        continue;
                    }
                }
                break;
            }
            if matched_inline {
                i += 1;
                continue;
            }
            if let Some(open) = collect_open_tag(&lines, i, "TabsTrigger") {
                if !open.self_closing {
                    let val = parse_tag_attr(&open.tag, "value");
                    let mut label_buf = String::new();
                    if let Some(close_pos) = open.remainder.find("</TabsTrigger>") {
                        label_buf.push_str(&open.remainder[..close_pos]);
                        i = open.next_line;
                    } else {
                        label_buf.push_str(&open.remainder);
                        i = open.next_line;
                        while i < lines.len() {
                            if let Some(close_pos) = lines[i].find("</TabsTrigger>") {
                                label_buf.push_str(&lines[i][..close_pos]);
                                i += 1;
                                break;
                            }
                            label_buf.push_str(lines[i].trim());
                            label_buf.push(' ');
                            i += 1;
                        }
                    }
                    if let Some(val) = val {
                        labels.insert(val, label_buf.trim().to_string());
                    }
                    continue;
                }
            }
            i += 1;
            continue;
        }

        // Collect <TabsContent value="...">...</TabsContent> (single- or multi-line open tag)
        if let Some(open) = collect_open_tag(&lines, i, "TabsContent") {
            if !open.self_closing {
                let value = parse_tag_attr(&open.tag, "value").unwrap_or_default();
                let after_open = open.remainder;

                let mut content_buf = String::new();
                if let Some(close_pos) = after_open.find("</TabsContent>") {
                    content_buf.push_str(&after_open[..close_pos]);
                    i = open.next_line;
                } else {
                    if !after_open.is_empty() {
                        content_buf.push_str(&after_open);
                        content_buf.push('\n');
                    }
                    i = open.next_line;
                    let mut inner_fence: Option<(char, usize)> = None;
                    let mut depth = 1usize;
                    while i < lines.len() {
                        let cur = lines[i];
                        let cur_trimmed = cur.trim();
                        if inner_fence.is_none() {
                            if starts_with_tag(cur_trimmed, "TabsContent")
                                && !cur_trimmed.ends_with("/>")
                            {
                                depth += 1;
                            } else if let Some(close_pos) = cur.find("</TabsContent>") {
                                depth -= 1;
                                if depth == 0 {
                                    let before = &cur[..close_pos];
                                    if !before.trim().is_empty() {
                                        content_buf.push_str(before);
                                        content_buf.push('\n');
                                    }
                                    i += 1;
                                    break;
                                }
                            }
                        }
                        update_fence_state(cur, &mut inner_fence);
                        content_buf.push_str(cur);
                        content_buf.push('\n');
                        i += 1;
                    }
                }

                let label = labels.get(&value).cloned().unwrap_or_else(|| value.clone());
                let blocks =
                    parse_blocks_inner(&content_buf, false, slug_counts, toc, heading_keywords);
                tabs.push(CodeTabData {
                    value,
                    label,
                    blocks,
                });
                continue;
            }
        }

        i += 1;
    }

    tabs
}

fn truncate_lines(raw: &str, max_lines: Option<usize>) -> String {
    let trimmed = raw.trim_end();
    match max_lines {
        Some(n) if n > 0 => trimmed.lines().take(n).collect::<Vec<_>>().join("\n"),
        _ => trimmed.to_string(),
    }
}

fn expand_clean_markdown(
    body: &str,
    demos: &BTreeMap<String, SourceBundle>,
    component_sources: &BTreeMap<String, SourceBundle>,
    file_sources: &BTreeMap<String, SourceBundle>,
    inline_sources: bool,
) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let mut out = String::new();
    let mut in_fence: Option<(char, usize)> = None;
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if in_fence.is_some() {
            out.push_str(line);
            out.push('\n');
            update_fence_state(line, &mut in_fence);
            i += 1;
            continue;
        }

        if fence_delimiter(line.trim_start()).is_some() {
            update_fence_state(line, &mut in_fence);
            out.push_str(line);
            out.push('\n');
            i += 1;
            continue;
        }

        // Strip <CodeTabs>, </CodeTabs>, <TabsContent ...>, </TabsContent>
        if trimmed == "</CodeTabs>" || trimmed == "</TabsContent>" || trimmed == "</Steps>" {
            i += 1;
            continue;
        }
        if let Some(open) = collect_open_tag(&lines, i, "CodeTabs") {
            i = open.next_line;
            continue;
        }
        if let Some(open) = collect_open_tag(&lines, i, "TabsContent") {
            i = open.next_line;
            continue;
        }
        if let Some(open) = collect_open_tag(&lines, i, "Steps") {
            i = open.next_line;
            continue;
        }

        // Strip entire <TabsList>...</TabsList>
        if trimmed == "<TabsList>" || trimmed.starts_with("<TabsList ") {
            if trimmed.contains("</TabsList>") {
                i += 1;
                continue;
            }
            i += 1;
            while i < lines.len() {
                if lines[i].contains("</TabsList>") {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }

        // Convert <Step ...>...</Step> to ### ...
        if let Some(open) = collect_open_tag(&lines, i, "Step") {
            if !open.self_closing {
                let after_open = open.remainder;
                let mut step_text = String::new();
                if let Some(close_pos) = after_open.find("</Step>") {
                    step_text.push_str(&after_open[..close_pos]);
                    i = open.next_line;
                } else {
                    if !after_open.trim().is_empty() {
                        step_text.push_str(after_open.trim());
                        step_text.push(' ');
                    }
                    i = open.next_line;
                    while i < lines.len() {
                        let cur = lines[i];
                        if let Some(close_pos) = cur.find("</Step>") {
                            step_text.push_str(&cur[..close_pos]);
                            i += 1;
                            break;
                        }
                        step_text.push_str(cur.trim());
                        step_text.push(' ');
                        i += 1;
                    }
                }
                out.push_str("### ");
                out.push_str(step_text.trim());
                out.push('\n');
                continue;
            }
        }

        if let Some((tag, next_i)) = collect_self_closing_tag(&lines, i, "ComponentPreview") {
            let name = parse_tag_attr(&tag, "name").unwrap_or_default();
            if inline_sources {
                if let Some(bundle) = demos.get(&name) {
                    out.push_str("```rust\n");
                    out.push_str(bundle.raw.trim_end());
                    out.push_str("\n```\n");
                } else {
                    out.push_str(&format!("<!-- ComponentPreview: {name} -->\n"));
                }
            } else {
                out.push_str(&format!("<!-- ComponentPreview: {name} -->\n"));
            }
            i = next_i;
            continue;
        }

        if let Some((tag, next_i)) = collect_self_closing_tag(&lines, i, "ComponentSource") {
            let name = parse_tag_attr(&tag, "name").unwrap_or_default();
            let src = parse_tag_attr(&tag, "src").filter(|s| !s.trim().is_empty());
            let title = parse_tag_attr(&tag, "title").unwrap_or_default();
            let language = infer_language(
                parse_tag_attr(&tag, "language"),
                &title,
                src.as_deref(),
            );
            let max_lines = parse_usize_attr(&tag, "maxLines")
                .or_else(|| parse_usize_attr(&tag, "max_lines"));
            let label = src.as_deref().unwrap_or(name.as_str());
            if inline_sources {
                let bundle = src
                    .as_deref()
                    .and_then(|s| file_sources.get(s))
                    .or_else(|| component_sources.get(&name))
                    .or_else(|| demos.get(&name));
                if let Some(bundle) = bundle {
                    out.push_str(&format!("```{language}\n"));
                    out.push_str(&truncate_lines(&bundle.raw, max_lines));
                    out.push_str("\n```\n");
                } else {
                    out.push_str(&format!("<!-- ComponentSource: {label} -->\n"));
                }
            } else {
                out.push_str(&format!("<!-- ComponentSource: {label} -->\n"));
            }
            i = next_i;
            continue;
        }

        if let Some(open) = collect_open_tag(&lines, i, "Callout") {
            if !open.self_closing {
                let kind = parse_tag_attr(&open.tag, "variant")
                    .or_else(|| parse_tag_attr(&open.tag, "type"))
                    .or_else(|| parse_tag_attr(&open.tag, "kind"))
                    .unwrap_or_else(|| "note".to_string());
                let title = parse_tag_attr(&open.tag, "title");
                let after_open = open.remainder;

                let mut inner = String::new();
                if let Some(close_pos) = after_open.find("</Callout>") {
                    inner.push_str(&after_open[..close_pos]);
                    i = open.next_line;
                } else {
                    if !after_open.is_empty() {
                        inner.push_str(&after_open);
                        inner.push('\n');
                    }
                    i = open.next_line;
                    let mut inner_fence: Option<(char, usize)> = None;
                    let mut depth = 1usize;
                    while i < lines.len() {
                        let cur = lines[i];
                        let cur_trimmed = cur.trim();
                        if inner_fence.is_none() {
                            if starts_with_tag(cur_trimmed, "Callout")
                                && !cur_trimmed.ends_with("/>")
                            {
                                depth += 1;
                            } else if let Some(close_pos) = cur.find("</Callout>") {
                                depth -= 1;
                                if depth == 0 {
                                    let before = &cur[..close_pos];
                                    if !before.trim().is_empty() {
                                        inner.push_str(before);
                                        inner.push('\n');
                                    }
                                    i += 1;
                                    break;
                                }
                            }
                        }
                        update_fence_state(cur, &mut inner_fence);
                        inner.push_str(cur);
                        inner.push('\n');
                        i += 1;
                    }
                }

                let label = kind.to_ascii_uppercase();
                if let Some(t) = title {
                    out.push_str(&format!("> [!{label}] {t}\n"));
                } else {
                    out.push_str(&format!("> [!{label}]\n"));
                }
                for inner_line in inner.trim().lines() {
                    if inner_line.trim().is_empty() {
                        out.push_str(">\n");
                    } else {
                        out.push_str("> ");
                        out.push_str(inner_line);
                        out.push('\n');
                    }
                }
                out.push('\n');
                continue;
            }
        }

        out.push_str(line);
        out.push('\n');
        i += 1;
    }

    out
}

fn slugify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "section".to_string()
    } else {
        out
    }
}

fn flush_html_events<'a>(events: &mut Vec<Event<'a>>, blocks: &mut Vec<ParsedBlock>) {
    if events.is_empty() {
        return;
    }
    let mut html_out = String::new();
    pulldown_cmark::html::push_html(&mut html_out, events.drain(..));
    if !html_out.trim().is_empty() {
        blocks.push(ParsedBlock::Html(html_out));
    }
}

fn compile_markdown_segment_blocks(
    body: &str,
    slug_counts: &mut HashMap<String, usize>,
    toc: &mut Vec<TocEntryData>,
    heading_keywords: &mut Vec<String>,
) -> Vec<ParsedBlock> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_HEADING_ATTRIBUTES;
    let parser = Parser::new_ext(body, options);

    let mut blocks: Vec<ParsedBlock> = Vec::new();
    let mut html_events: Vec<Event<'_>> = Vec::new();
    let mut container_depth: usize = 0;

    let mut in_heading: Option<(HeadingLevel, Option<CowStr<'_>>)> = None;
    let mut heading_events: Vec<Event<'_>> = Vec::new();
    let mut heading_text = String::new();

    let mut in_paragraph = false;
    let mut paragraph_events: Vec<Event<'_>> = Vec::new();

    let mut in_code_block: Option<String> = None;
    let mut code_buffer = String::new();

    for event in parser {
        if let Some(ref lang) = in_code_block {
            match event {
                Event::Text(t) => code_buffer.push_str(&t),
                Event::End(TagEnd::CodeBlock) => {
                    let meta = parse_fence_info(lang);
                    let highlighted = highlight_code_lines_with_chars(
                        &meta.lang,
                        &code_buffer,
                        &meta.highlighted_lines,
                        &meta.highlighted_chars,
                    );
                    if container_depth == 0 {
                        flush_html_events(&mut html_events, &mut blocks);
                        blocks.push(ParsedBlock::CodeBlock {
                            lang: meta.lang,
                            title: meta.title,
                            show_line_numbers: meta.show_line_numbers,
                            collapsible: meta.collapsible,
                            raw: code_buffer.clone(),
                            highlighted,
                        });
                    } else {
                        let lang_attr = html_escape(&meta.lang);
                        let html = format!(
                            r#"<figure data-rehype-pretty-code-figure=""><pre data-not-typeset="" data-language="{lang_attr}" class="no-scrollbar min-w-0 overflow-x-auto px-4 py-3.5 outline-none"><code data-language="{lang_attr}">{highlighted}</code></pre></figure>"#
                        );
                        html_events.push(Event::Html(html.into()));
                    }
                    in_code_block = None;
                    code_buffer.clear();
                }
                _ => {}
            }
            continue;
        }

        if let Some((level, orig_id)) = in_heading.take() {
            match event {
                Event::End(TagEnd::Heading(_)) => {
                    let level_num = match level {
                        HeadingLevel::H1 => 1,
                        HeadingLevel::H2 => 2,
                        HeadingLevel::H3 => 3,
                        HeadingLevel::H4 => 4,
                        HeadingLevel::H5 => 5,
                        HeadingLevel::H6 => 6,
                    };
                    let base_slug = orig_id
                        .map(|s| s.into_string())
                        .unwrap_or_else(|| slugify(&heading_text));
                    let unique_slug = allocate_slug(slug_counts, base_slug);
                    if matches!(level, HeadingLevel::H2 | HeadingLevel::H3) {
                        heading_keywords.push(heading_text.trim().to_string());
                        toc.push(TocEntryData {
                            id: unique_slug.clone(),
                            text: heading_text.trim().to_string(),
                            level: level_num,
                        });
                    }
                    let mut inner_html = String::new();
                    pulldown_cmark::html::push_html(&mut inner_html, heading_events.drain(..));
                    let anchor_html = format_heading_anchor(&unique_slug, &inner_html);
                    if container_depth == 0 {
                        blocks.push(ParsedBlock::Heading {
                            level: level_num,
                            id: unique_slug,
                            html: anchor_html,
                        });
                    } else {
                        html_events.push(Event::Start(Tag::Heading {
                            level,
                            id: Some(CowStr::from(unique_slug)),
                            classes: Vec::new(),
                            attrs: Vec::new(),
                        }));
                        html_events.push(Event::Html(anchor_html.into()));
                        html_events.push(Event::End(TagEnd::Heading(level)));
                    }
                    heading_text.clear();
                }
                other => {
                    match &other {
                        Event::Text(t) | Event::Code(t) => heading_text.push_str(t),
                        Event::SoftBreak | Event::HardBreak => heading_text.push(' '),
                        _ => {}
                    }
                    heading_events.push(other);
                    in_heading = Some((level, orig_id));
                }
            }
            continue;
        }

        if in_paragraph {
            match event {
                Event::End(TagEnd::Paragraph) => {
                    let mut inner_html = String::new();
                    pulldown_cmark::html::push_html(&mut inner_html, paragraph_events.drain(..));
                    if !inner_html.trim().is_empty() {
                        blocks.push(ParsedBlock::Paragraph(inner_html));
                    }
                    in_paragraph = false;
                }
                other => paragraph_events.push(other),
            }
            continue;
        }

        match event {
            Event::Start(Tag::Heading { level, id, .. }) => {
                if container_depth == 0 {
                    flush_html_events(&mut html_events, &mut blocks);
                }
                in_heading = Some((level, id));
                heading_events.clear();
                heading_text.clear();
            }
            Event::Start(Tag::Paragraph) if container_depth == 0 => {
                flush_html_events(&mut html_events, &mut blocks);
                in_paragraph = true;
                paragraph_events.clear();
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) => {
                in_code_block = Some(lang.trim().to_string());
                code_buffer.clear();
            }
            Event::Start(Tag::Table(alignments)) => {
                container_depth += 1;
                html_events.push(Event::Html(
                    r#"<div class="typeset-scroll no-scrollbar scroll-fade-x *:[table]:w-full">"#
                        .into(),
                ));
                html_events.push(Event::Start(Tag::Table(alignments)));
            }
            Event::End(TagEnd::Table) => {
                html_events.push(Event::End(TagEnd::Table));
                html_events.push(Event::Html("</div>".into()));
                container_depth = container_depth.saturating_sub(1);
            }
            Event::Start(tag) => {
                if matches!(
                    tag,
                    Tag::BlockQuote(_)
                        | Tag::List(_)
                        | Tag::Item
                        | Tag::HtmlBlock
                        | Tag::FootnoteDefinition(_)
                        | Tag::MetadataBlock(_)
                ) {
                    container_depth += 1;
                }
                html_events.push(Event::Start(tag));
            }
            Event::End(tag_end) => {
                if matches!(
                    tag_end,
                    TagEnd::BlockQuote(_)
                        | TagEnd::List(_)
                        | TagEnd::Item
                        | TagEnd::HtmlBlock
                        | TagEnd::FootnoteDefinition
                        | TagEnd::MetadataBlock(_)
                ) {
                    container_depth = container_depth.saturating_sub(1);
                }
                html_events.push(Event::End(tag_end));
            }
            other => html_events.push(other),
        }
    }

    flush_html_events(&mut html_events, &mut blocks);
    blocks
}

fn emit_blocks(out: &mut String, blocks: &[ParsedBlock], indent: usize) {
    let pad = " ".repeat(indent);
    out.push_str("&[\n");
    for block in blocks {
        match block {
            ParsedBlock::Html(html) => {
                out.push_str(&format!("{pad}    DocBlock::Html({html:?}),\n"));
            }
            ParsedBlock::Paragraph(html) => {
                out.push_str(&format!("{pad}    DocBlock::Paragraph({html:?}),\n"));
            }
            ParsedBlock::Heading { level, id, html } => {
                out.push_str(&format!(
                    "{pad}    DocBlock::Heading {{ level: {level}, id: {id:?}, html: {html:?} }},\n"
                ));
            }
            ParsedBlock::CodeBlock {
                lang,
                title,
                show_line_numbers,
                collapsible,
                raw,
                highlighted,
            } => {
                out.push_str(&format!(
                    "{pad}    DocBlock::CodeBlock {{ lang: {lang:?}, title: {title:?}, show_line_numbers: {show_line_numbers}, collapsible: {collapsible}, raw: {raw:?}, highlighted: {highlighted:?} }},\n"
                ));
            }
            ParsedBlock::CodeTabs { tabs } => {
                out.push_str(&format!("{pad}    DocBlock::CodeTabs {{ tabs: &[\n"));
                for tab in tabs {
                    out.push_str(&format!("{pad}        CodeTab {{\n"));
                    out.push_str(&format!("{pad}            value: {:?},\n", tab.value));
                    out.push_str(&format!("{pad}            label: {:?},\n", tab.label));
                    out.push_str(&format!("{pad}            blocks: "));
                    emit_blocks(out, &tab.blocks, indent + 12);
                    out.push_str(",\n");
                    out.push_str(&format!("{pad}        }},\n"));
                }
                out.push_str(&format!("{pad}    ] }},\n"));
            }
            ParsedBlock::StepHeading { id, html } => {
                out.push_str(&format!(
                    "{pad}    DocBlock::StepHeading {{ id: {id:?}, html: {html:?} }},\n"
                ));
            }
            ParsedBlock::ComponentPreview {
                name,
                description,
                align,
                hide_code,
                chrome_less_on_mobile,
                caption,
                preview_class,
                class,
                direction,
                preview_type,
            } => {
                out.push_str(&format!(
                    "{pad}    DocBlock::ComponentPreview {{ name: {name:?}, description: {description:?}, align: {align:?}, hide_code: {hide_code}, chrome_less_on_mobile: {chrome_less_on_mobile}, caption: {caption:?}, preview_class: {preview_class:?}, class: {class:?}, direction: {direction:?}, preview_type: {preview_type:?} }},\n"
                ));
            }
            ParsedBlock::ComponentSource {
                name,
                src,
                title,
                collapsible,
                language,
                max_lines,
                class,
            } => {
                out.push_str(&format!(
                    "{pad}    DocBlock::ComponentSource {{ name: {name:?}, src: {src:?}, title: {title:?}, collapsible: {collapsible}, language: {language:?}, max_lines: {max_lines:?}, class: {class:?} }},\n"
                ));
            }
            ParsedBlock::Callout {
                kind,
                title,
                class,
                icon,
                blocks: inner,
            } => {
                out.push_str(&format!(
                    "{pad}    DocBlock::Callout {{ kind: {kind:?}, title: {title:?}, class: {class:?}, icon: {icon:?}, blocks: "
                ));
                emit_blocks(out, inner, indent + 4);
                out.push_str(" },\n");
            }
            ParsedBlock::Steps {
                class,
                blocks: inner,
            } => {
                out.push_str(&format!(
                    "{pad}    DocBlock::Steps {{ class: {class:?}, blocks: "
                ));
                emit_blocks(out, inner, indent + 4);
                out.push_str(" },\n");
            }
        }
    }
    out.push_str(&format!("{pad}]"));
}

fn build_components_index_markdown(docs: &[CompiledDoc]) -> String {
    let mut components: Vec<&CompiledDoc> = docs.iter().filter(|d| d.is_component).collect();
    components.sort_by(|a, b| {
        a.title
            .to_ascii_lowercase()
            .cmp(&b.title.to_ascii_lowercase())
            .then_with(|| a.slug.cmp(&b.slug))
    });

    let mut out = String::new();
    out.push_str("# Components\n\n");
    out.push_str(
        "> Here you can find all the components available in the library. We are working on adding more components.\n\n",
    );
    for doc in components {
        let desc = doc.description.trim();
        if desc.is_empty() {
            out.push_str(&format!("- [{}]({SITE_ORIGIN}{})\n", doc.title, doc.path));
        } else {
            out.push_str(&format!(
                "- [{}]({SITE_ORIGIN}{}): {}\n",
                doc.title, doc.path, desc
            ));
        }
    }
    out
}

fn write_docs_gen(
    out_path: &Path,
    version: &str,
    components_index_md: &str,
    docs: &[CompiledDoc],
    demos: &BTreeMap<String, SourceBundle>,
    chart_sources: &BTreeMap<String, SourceBundle>,
    component_sources: &BTreeMap<String, SourceBundle>,
    file_sources: &BTreeMap<String, SourceBundle>,
    block_sources: &BTreeMap<String, SourceBundle>,
) {
    let mut out = String::new();

    out.push_str(&format!(
        "pub const SHADCN_DIOXUS_VERSION: &str = {version:?};\n\n"
    ));
    out.push_str(&format!(
        "pub const COMPONENTS_INDEX_RAW_MD: &str = {components_index_md:?};\n\n"
    ));

    out.push_str("static ALL_DOCS: &[DocPage] = &[\n");
    for doc in docs {
        out.push_str("    DocPage {\n");
        out.push_str(&format!("        slug: {:?},\n", doc.slug));
        out.push_str(&format!("        path: {:?},\n", doc.path));
        out.push_str(&format!("        title: {:?},\n", doc.title));
        out.push_str(&format!("        description: {:?},\n", doc.description));
        out.push_str(&format!("        section: {:?},\n", doc.section));
        out.push_str(&format!("        doc_url: {:?},\n", doc.doc_url));
        out.push_str(&format!("        api_url: {:?},\n", doc.api_url));
        out.push_str("        blocks: ");
        emit_blocks(&mut out, &doc.blocks, 8);
        out.push_str(",\n");
        out.push_str("        toc: &[\n");
        for item in &doc.toc {
            out.push_str(&format!(
                "            TocEntry {{ id: {:?}, text: {:?}, level: {} }},\n",
                item.id, item.text, item.level
            ));
        }
        out.push_str("        ],\n");
        out.push_str(&format!("        raw_md: {:?},\n", doc.fallback_md));
        out.push_str(&format!("        is_component: {},\n", doc.is_component));
        out.push_str("    },\n");
    }
    out.push_str("];\n\n");

    // Group sections preserving sorted doc order
    let mut section_order: Vec<&str> = Vec::new();
    for doc in docs {
        if !section_order.contains(&doc.section.as_str()) {
            section_order.push(doc.section.as_str());
        }
    }

    out.push_str("static NAV_SECTIONS: &[NavSection] = &[\n");
    for section in &section_order {
        out.push_str("    NavSection {\n");
        out.push_str(&format!("        title: {section:?},\n"));
        out.push_str("        items: &[\n");
        for doc in docs.iter().filter(|d| d.section == *section) {
            out.push_str("            NavItem {\n");
            out.push_str(&format!("                title: {:?},\n", doc.title));
            out.push_str(&format!("                path: {:?},\n", doc.path));
            out.push_str(&format!("                section: {:?},\n", doc.section));
            out.push_str(&format!(
                "                description: {:?},\n",
                doc.description
            ));
            out.push_str("            },\n");
        }
        out.push_str("        ],\n");
        out.push_str("    },\n");
    }
    out.push_str("];\n\n");

    out.push_str("static SEARCH_INDEX: &[SearchEntry] = &[\n");
    for doc in docs {
        out.push_str("    SearchEntry {\n");
        out.push_str(&format!("        title: {:?},\n", doc.title));
        out.push_str(&format!("        path: {:?},\n", doc.path));
        out.push_str(&format!("        slug: {:?},\n", doc.slug));
        out.push_str(&format!("        section: {:?},\n", doc.section));
        out.push_str(&format!("        description: {:?},\n", doc.description));
        out.push_str("        keywords: &[");
        for entry in &doc.toc {
            out.push_str(&format!("{:?}, ", entry.text));
        }
        out.push_str("],\n");
        out.push_str("    },\n");
    }
    out.push_str("];\n\n");

    out.push_str("pub fn demo_source(name: &str) -> Option<&'static str> {\n");
    out.push_str("    match name {\n");
    for (name, bundle) in demos {
        out.push_str(&format!("        {name:?} => Some({:?}),\n", bundle.raw));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("pub fn highlighted_demo(name: &str) -> Option<&'static str> {\n");
    out.push_str("    match name {\n");
    for (name, bundle) in demos {
        out.push_str(&format!("        {name:?} => Some({:?}),\n", bundle.highlighted));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("pub fn chart_source(name: &str) -> Option<&'static str> {\n");
    out.push_str("    match name {\n");
    for (name, bundle) in chart_sources {
        out.push_str(&format!("        {name:?} => Some({:?}),\n", bundle.raw));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("pub fn highlighted_chart(name: &str) -> Option<&'static str> {\n");
    out.push_str("    match name {\n");
    for (name, bundle) in chart_sources {
        out.push_str(&format!("        {name:?} => Some({:?}),\n", bundle.highlighted));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("pub fn component_source(name: &str) -> Option<&'static str> {\n");
    out.push_str("    match name {\n");
    for (name, bundle) in component_sources {
        out.push_str(&format!("        {name:?} => Some({:?}),\n", bundle.raw));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("pub fn highlighted_component_source(name: &str) -> Option<&'static str> {\n");
    out.push_str("    match name {\n");
    for (name, bundle) in component_sources {
        out.push_str(&format!("        {name:?} => Some({:?}),\n", bundle.highlighted));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("pub fn file_source(src: &str) -> Option<&'static str> {\n");
    out.push_str("    match src {\n");
    for (src, bundle) in file_sources {
        out.push_str(&format!("        {src:?} => Some({:?}),\n", bundle.raw));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("pub fn highlighted_file_source(src: &str) -> Option<&'static str> {\n");
    out.push_str("    match src {\n");
    for (src, bundle) in file_sources {
        out.push_str(&format!("        {src:?} => Some({:?}),\n", bundle.highlighted));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out.push_str("static BLOCK_SOURCES: &[(&str, &str)] = &[\n");
    for (name, bundle) in block_sources {
        out.push_str(&format!("    ({name:?}, {:?}),\n", bundle.raw));
    }
    out.push_str("];\n\n");

    out.push_str("static HIGHLIGHTED_BLOCK_SOURCES: &[(&str, &str)] = &[\n");
    for (name, bundle) in block_sources {
        out.push_str(&format!("    ({name:?}, {:?}),\n", bundle.highlighted));
    }
    out.push_str("];\n\n");

    emit_synthetic_test_fixtures(&mut out);

    fs::write(out_path, out).expect("write docs_gen.rs");
}

fn emit_synthetic_test_fixtures(out: &mut String) {
    const SYNTHETIC_MD: &str = r##"Intro paragraph with **bold** and `code`.

## Overview

<ComponentPreview
  name="sidebar-07"
  previewClassName="h-auto [&>div]:max-w-xs"
  className="mb-8 overflow-visible"
  direction="rtl"
  type="block"
  caption="Block preview caption."
/>

<ComponentSource
  src="crates/registry/src/hooks/use_mobile.rs"
  title="src/hooks/use_mobile.rs"
  maxLines={12}
  className="my-4"
/>

<ComponentSource name="use-mobile" title="styles/theme.css" />

<Callout
  variant="warning"
  title="Nested Callout"
  className="bg-amber-50"
  icon="info"
>
First paragraph inside callout.

```zsh
shadcn-dioxus add accordion
```
</Callout>

<Steps className="mb-0 pt-2">

### First step heading

Paragraph right after step heading.

<Step className="mt-4">Second step heading</Step>

</Steps>

### Notes

First notes section.

## Details

### Notes

Second notes section for slug deduplication.

```markdown
<ComponentPreview name="ignored-in-fence" />
```

```rust showLineNumbers {2} /dir="rtl"/
let raw = r#"hello "world" [not-end]"#;
let attr = dir="rtl";
```

```diff
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,2 +1,2 @@
-old_line();
+new_line();
 context_line();
```
"##;

    let mut slug_counts: HashMap<String, usize> = HashMap::new();
    let mut toc: Vec<TocEntryData> = Vec::new();
    let mut heading_keywords: Vec<String> = Vec::new();
    let blocks = parse_blocks(
        SYNTHETIC_MD,
        &mut slug_counts,
        &mut toc,
        &mut heading_keywords,
    );

    out.push_str("#[cfg(test)]\n");
    out.push_str("pub(crate) static SYNTHETIC_FIXTURE_BLOCKS: &[DocBlock] = ");
    emit_blocks(out, &blocks, 0);
    out.push_str(";\n\n");

    out.push_str("#[cfg(test)]\n");
    out.push_str("pub(crate) static SYNTHETIC_FIXTURE_TOC: &[TocEntry] = &[\n");
    for item in &toc {
        out.push_str(&format!(
            "    TocEntry {{ id: {:?}, text: {:?}, level: {} }},\n",
            item.id, item.text, item.level
        ));
    }
    out.push_str("];\n\n");

    let demo_key_inputs = [
        "accordion_demo.rs",
        "forms_demo.rs",
        "accordion/demo.rs",
        "accordion/basic.rs",
        "alert_dialog/small_media.rs",
        "accordion/mod.rs",
        "README.md",
    ];
    out.push_str("#[cfg(test)]\n");
    out.push_str("pub(crate) static SYNTHETIC_DEMO_KEY_CASES: &[(&str, Option<&str>)] = &[\n");
    for rel in demo_key_inputs {
        let mapped = demo_key_from_rel_path(Path::new(rel));
        out.push_str(&format!("    ({rel:?}, {mapped:?}),\n"));
    }
    out.push_str("];\n");
}

fn read_parent_crate_version(manifest_dir: &Path) -> String {
    let parent_manifest = manifest_dir.join("../Cargo.toml");
    let raw = fs::read_to_string(&parent_manifest)
        .unwrap_or_else(|e| panic!("read {}: {e}", parent_manifest.display()));
    let mut in_package = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_package = trimmed == "[package]";
            continue;
        }
        if in_package {
            if let Some(rest) = trimmed.strip_prefix("version") {
                let rest = rest.trim_start();
                if let Some(val) = rest.strip_prefix('=') {
                    let version = val
                        .split('#')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .trim_matches('"')
                        .to_string();
                    if !version.is_empty() {
                        return version;
                    }
                }
            }
        }
    }
    panic!(
        "missing [package].version in {}",
        parent_manifest.display()
    );
}

fn write_public_outputs(public_dir: &Path, docs: &[CompiledDoc], components_index_md: &str) {
    let _ = fs::create_dir_all(public_dir);

    for doc in docs {
        let target_file = public_dir.join("docs").join(format!("{}.md", doc.slug));
        if let Some(parent) = target_file.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(&target_file, &doc.public_md)
            .unwrap_or_else(|e| panic!("write {}: {e}", target_file.display()));
    }

    // public/docs/components.md
    let components_index_file = public_dir.join("docs").join("components.md");
    if let Some(parent) = components_index_file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&components_index_file, components_index_md)
        .unwrap_or_else(|e| panic!("write {}: {e}", components_index_file.display()));

    // public/llms.txt
    let mut llms = String::new();
    llms.push_str("# shadcn-dioxus\n\n");
    llms.push_str(
        "> Accessible, copy-pasteable UI components for Dioxus built on Monoxus primitives and Tailwind CSS v4.\n\n",
    );

    let mut sections: Vec<&str> = Vec::new();
    for doc in docs {
        if !sections.contains(&doc.section.as_str()) {
            sections.push(doc.section.as_str());
        }
    }
    for section in sections {
        llms.push_str(&format!("## {section}\n\n"));
        for doc in docs.iter().filter(|d| d.section == section) {
            llms.push_str(&format!(
                "- [{}](/docs/{}.md): {}\n",
                doc.title, doc.slug, doc.description
            ));
        }
        llms.push('\n');
    }
    fs::write(public_dir.join("llms.txt"), llms).expect("write public/llms.txt");

    // public/search-index.json
    let mut json = String::from("[\n");
    for (idx, doc) in docs.iter().enumerate() {
        if idx > 0 {
            json.push_str(",\n");
        }
        json.push_str(&format!(
            "  {{\"title\": {}, \"description\": {}, \"section\": {}, \"path\": {}, \"keywords\": {}}}",
            json_escape(&doc.title),
            json_escape(&doc.description),
            json_escape(&doc.section),
            json_escape(&doc.path),
            json_escape(&doc.keywords),
        ));
    }
    json.push_str("\n]\n");
    fs::write(public_dir.join("search-index.json"), json)
        .expect("write public/search-index.json");

    // public/sitemap.xml
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let mut push_url = |path: &str| {
        let loc = format!("{SITE_ORIGIN}{path}");
        sitemap.push_str(&format!("  <url><loc>{}</loc></url>\n", html_escape(&loc)));
    };
    push_url("/");
    push_url("/docs/components");
    for doc in docs {
        push_url(&doc.path);
    }
    sitemap.push_str("</urlset>\n");
    fs::write(public_dir.join("sitemap.xml"), sitemap).expect("write public/sitemap.xml");

    // public/robots.txt
    let robots = format!("User-agent: *\nAllow: /\n\nSitemap: {SITE_ORIGIN}/sitemap.xml\n");
    fs::write(public_dir.join("robots.txt"), robots).expect("write public/robots.txt");
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

fn push_span(out: &mut String, cls: &str, text: &str) {
    for (idx, part) in text.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        if !part.is_empty() {
            out.push_str("<span class=\"");
            out.push_str(cls);
            out.push_str("\">");
            out.push_str(&html_escape(part));
            out.push_str("</span>");
        }
    }
}

enum HtmlToken<'a> {
    OpenTag(&'a str),
    CloseTag(&'a str),
    TextChar(char, &'a str),
}

fn tokenize_highlighted_line(line: &str) -> Vec<HtmlToken<'_>> {
    let mut tokens = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(end_rel) = line[i..].find('>') {
                let tag = &line[i..=i + end_rel];
                if tag.starts_with("</") {
                    tokens.push(HtmlToken::CloseTag(tag));
                } else {
                    tokens.push(HtmlToken::OpenTag(tag));
                }
                i += end_rel + 1;
                continue;
            }
        }
        if bytes[i] == b'&' {
            let rest = &line[i..];
            if rest.starts_with("&amp;") {
                tokens.push(HtmlToken::TextChar('&', &line[i..i + 5]));
                i += 5;
                continue;
            } else if rest.starts_with("&lt;") {
                tokens.push(HtmlToken::TextChar('<', &line[i..i + 4]));
                i += 4;
                continue;
            } else if rest.starts_with("&gt;") {
                tokens.push(HtmlToken::TextChar('>', &line[i..i + 4]));
                i += 4;
                continue;
            } else if rest.starts_with("&quot;") {
                tokens.push(HtmlToken::TextChar('"', &line[i..i + 6]));
                i += 6;
                continue;
            } else if rest.starts_with("&#39;") {
                tokens.push(HtmlToken::TextChar('\'', &line[i..i + 5]));
                i += 5;
                continue;
            }
        }
        let ch = line[i..].chars().next().unwrap();
        tokens.push(HtmlToken::TextChar(ch, &line[i..i + ch.len_utf8()]));
        i += ch.len_utf8();
    }
    tokens
}

fn apply_char_highlights(line_html: &str, patterns: &[String]) -> String {
    if patterns.is_empty() {
        return line_html.to_string();
    }
    let tokens = tokenize_highlighted_line(line_html);
    let mut plain = String::new();
    let mut char_to_tok: Vec<usize> = Vec::new();
    for (tok_idx, tok) in tokens.iter().enumerate() {
        if let HtmlToken::TextChar(ch, _) = tok {
            plain.push(*ch);
            char_to_tok.push(tok_idx);
        }
    }
    if plain.is_empty() {
        return line_html.to_string();
    }

    // Map byte offsets in `plain` -> char index
    let mut byte_to_char: Vec<(usize, usize)> = plain
        .char_indices()
        .enumerate()
        .map(|(ci, (bi, _))| (bi, ci))
        .collect();
    byte_to_char.push((plain.len(), char_to_tok.len()));

    let byte_pos_to_char_idx = |byte_pos: usize| -> usize {
        byte_to_char
            .binary_search_by_key(&byte_pos, |&(bi, _)| bi)
            .map(|i| byte_to_char[i].1)
            .unwrap_or(char_to_tok.len())
    };

    // Collect non-overlapping char-index match intervals [start_ci, end_ci)
    let mut intervals: Vec<(usize, usize)> = Vec::new();
    for pat in patterns {
        if pat.is_empty() {
            continue;
        }
        let mut search_from = 0;
        while let Some(rel) = plain[search_from..].find(pat.as_str()) {
            let abs = search_from + rel;
            let start_ci = byte_pos_to_char_idx(abs);
            let end_ci = byte_pos_to_char_idx(abs + pat.len());
            if start_ci < end_ci {
                intervals.push((start_ci, end_ci));
            }
            search_from = abs + pat.len();
        }
    }
    if intervals.is_empty() {
        return line_html.to_string();
    }
    intervals.sort_by_key(|&(s, e)| (s, std::cmp::Reverse(e)));
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (s, e) in intervals {
        if let Some(&(_, last_e)) = merged.last() {
            if s < last_e {
                continue;
            }
        }
        merged.push((s, e));
    }

    // Emit balanced HTML wrapping each matched span in <span data-highlighted-chars="">...</span>
    let mut out = String::with_capacity(line_html.len() + merged.len() * 40);
    let mut open_stack: Vec<&str> = Vec::new();
    let mut next_match_idx = 0usize;
    let mut tok_idx = 0usize;

    while tok_idx < tokens.len() {
        if next_match_idx < merged.len() {
            let (start_ci, end_ci) = merged[next_match_idx];
            let start_tok = char_to_tok[start_ci];
            let end_tok = char_to_tok[end_ci - 1];
            if tok_idx == start_tok {
                // Close any currently open highlight spans before starting the char highlight
                for _ in 0..open_stack.len() {
                    out.push_str("</span>");
                }
                out.push_str("<span data-highlighted-chars=\"\">");
                let mut inner_idx = start_tok;
                while inner_idx <= end_tok {
                    match tokens[inner_idx] {
                        HtmlToken::OpenTag(t) => open_stack.push(t),
                        HtmlToken::CloseTag(_) => {
                            open_stack.pop();
                        }
                        HtmlToken::TextChar(_, raw) => out.push_str(raw),
                    }
                    inner_idx += 1;
                }
                out.push_str("</span>");
                // Reopen any outer highlight spans that are still active after the match
                for tag in &open_stack {
                    out.push_str(tag);
                }
                tok_idx = end_tok + 1;
                next_match_idx += 1;
                continue;
            }
        }

        match tokens[tok_idx] {
            HtmlToken::OpenTag(t) => {
                open_stack.push(t);
                out.push_str(t);
            }
            HtmlToken::CloseTag(t) => {
                open_stack.pop();
                out.push_str(t);
            }
            HtmlToken::TextChar(_, raw) => out.push_str(raw),
        }
        tok_idx += 1;
    }

    out
}

fn wrap_highlighted_lines(
    highlighted: &str,
    highlighted_lines: &HashSet<usize>,
    highlighted_chars: &[String],
) -> String {
    let trimmed = highlighted.strip_suffix('\n').unwrap_or(highlighted);
    let mut out = String::with_capacity(trimmed.len() + 256);
    for (idx, line) in trimmed.split('\n').enumerate() {
        let line_no = idx + 1;
        let line_content = if highlighted_chars.is_empty() {
            line.to_string()
        } else {
            apply_char_highlights(line, highlighted_chars)
        };
        if highlighted_lines.contains(&line_no) {
            out.push_str("<span data-line=\"\" data-highlighted-line=\"\">");
        } else {
            out.push_str("<span data-line=\"\">");
        }
        out.push_str(&line_content);
        out.push_str("</span>\n");
    }
    out
}

fn highlight_code_lines(lang: &str, code: &str, highlighted_lines: &HashSet<usize>) -> String {
    highlight_code_lines_with_chars(lang, code, highlighted_lines, &[])
}

fn highlight_code_lines_with_chars(
    lang: &str,
    code: &str,
    highlighted_lines: &HashSet<usize>,
    highlighted_chars: &[String],
) -> String {
    let highlighted = highlight_code(lang, code);
    wrap_highlighted_lines(&highlighted, highlighted_lines, highlighted_chars)
}

fn highlight_code(lang: &str, code: &str) -> String {
    match lang.to_ascii_lowercase().as_str() {
        "rust" | "rs" => highlight_rust(code),
        "toml" => highlight_toml(code),
        "css" => highlight_css(code),
        "bash" | "sh" | "zsh" | "shell" => highlight_bash(code),
        "json" | "jsonc" => highlight_json(code),
        "diff" | "patch" => highlight_diff(code),
        _ => html_escape(code),
    }
}

fn highlight_diff(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);
    for (idx, line) in code.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        if line.starts_with("+++")
            || line.starts_with("---")
            || line.starts_with("diff ")
            || line.starts_with("index ")
        {
            push_span(&mut out, "hl-cm", line);
        } else if line.starts_with("@@") {
            push_span(&mut out, "hl-attr", line);
        } else if line.starts_with('+') {
            push_span(&mut out, "hl-diff-add", line);
        } else if line.starts_with('-') {
            push_span(&mut out, "hl-diff-del", line);
        } else {
            out.push_str(&html_escape(line));
        }
    }
    out
}

fn try_scan_rust_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
    let len = bytes.len();
    let mut j = start;
    if j < len && (bytes[j] == b'b' || bytes[j] == b'c') {
        j += 1;
    }
    if j >= len || bytes[j] != b'r' {
        return None;
    }
    j += 1;
    let mut hashes = 0usize;
    while j < len && bytes[j] == b'#' {
        hashes += 1;
        j += 1;
    }
    if j >= len || bytes[j] != b'"' {
        return None;
    }
    j += 1;
    while j < len {
        if bytes[j] == b'"' {
            let mut matched = 0usize;
            while matched < hashes && j + 1 + matched < len && bytes[j + 1 + matched] == b'#' {
                matched += 1;
            }
            if matched == hashes {
                return Some(j + 1 + hashes);
            }
        }
        j += 1;
    }
    Some(len)
}

fn highlight_rust(code: &str) -> String {
    const KEYWORDS: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
        "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait",
        "true", "type", "unsafe", "use", "where", "while",
    ];
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len * 2);
    let mut i = 0;

    while i < len {
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            push_span(&mut out, "hl-cm", &code[start..i]);
            continue;
        }
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            push_span(&mut out, "hl-cm", &code[start..i]);
            continue;
        }
        if bytes[i] == b'#'
            && (i + 1 < len
                && (bytes[i + 1] == b'['
                    || (bytes[i + 1] == b'!' && i + 2 < len && bytes[i + 2] == b'[')))
        {
            let start = i;
            let mut depth = 0usize;
            while i < len {
                if let Some(raw_end) = try_scan_rust_raw_string(bytes, i) {
                    i = raw_end;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    while i < len {
                        if bytes[i] == b'\\' && i + 1 < len {
                            i += 2;
                            continue;
                        }
                        if bytes[i] == b'"' {
                            i += 1;
                            break;
                        }
                        i += 1;
                    }
                    continue;
                }
                if bytes[i] == b'[' {
                    depth += 1;
                } else if bytes[i] == b']' {
                    depth = depth.saturating_sub(1);
                    i += 1;
                    if depth == 0 {
                        break;
                    }
                    continue;
                }
                i += 1;
            }
            push_span(&mut out, "hl-attr", &code[start..i]);
            continue;
        }
        if let Some(raw_end) = try_scan_rust_raw_string(bytes, i) {
            push_span(&mut out, "hl-str", &code[i..raw_end]);
            i = raw_end;
            continue;
        }
        if (bytes[i] == b'b' || bytes[i] == b'c') && i + 1 < len && bytes[i + 1] == b'"' {
            let start = i;
            i += 2;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_span(&mut out, "hl-str", &code[start..i]);
            continue;
        }
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_span(&mut out, "hl-str", &code[start..i]);
            continue;
        }
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
            {
                i += 1;
            }
            push_span(&mut out, "hl-num", &code[start..i]);
            continue;
        }
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &code[start..i];
            if i < len && bytes[i] == b'!' {
                i += 1;
                push_span(&mut out, "hl-mac", &code[start..i]);
            } else if KEYWORDS.contains(&ident) {
                push_span(&mut out, "hl-kw", ident);
            } else if ident.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                push_span(&mut out, "hl-ty", ident);
            } else if i < len && bytes[i] == b'(' {
                push_span(&mut out, "hl-fn", ident);
            } else {
                out.push_str(&html_escape(ident));
            }
            continue;
        }

        let ch = code[i..].chars().next().unwrap();
        out.push_str(&html_escape(&code[i..i + ch.len_utf8()]));
        i += ch.len_utf8();
    }

    out
}

fn highlight_toml(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);
    for (idx, line) in code.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            push_span(&mut out, "hl-cm", line);
        } else if trimmed.starts_with('[') {
            push_span(&mut out, "hl-ty", line);
        } else if let Some(eq_pos) = line.find('=') {
            let key = &line[..eq_pos];
            let rest = &line[eq_pos..];
            push_span(&mut out, "hl-attr", key);
            out.push('=');
            highlight_toml_value(&rest[1..], &mut out);
        } else {
            out.push_str(&html_escape(line));
        }
    }
    out
}

fn highlight_toml_value(val: &str, out: &mut String) {
    let bytes = val.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_span(out, "hl-str", &val[start..i]);
        } else if bytes[i] == b'#' {
            push_span(out, "hl-cm", &val[i..]);
            break;
        } else if val[i..].starts_with("true") || val[i..].starts_with("false") {
            let kw = if val[i..].starts_with("true") {
                "true"
            } else {
                "false"
            };
            push_span(out, "hl-kw", kw);
            i += kw.len();
        } else if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            push_span(out, "hl-num", &val[start..i]);
        } else {
            let ch = val[i..].chars().next().unwrap();
            out.push_str(&html_escape(&val[i..i + ch.len_utf8()]));
            i += ch.len_utf8();
        }
    }
}

fn highlight_css(code: &str) -> String {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len * 2);
    let mut i = 0;
    while i < len {
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            push_span(&mut out, "hl-cm", &code[start..i]);
            continue;
        }
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == q {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_span(&mut out, "hl-str", &code[start..i]);
            continue;
        }
        if bytes[i] == b'[' {
            let start = i;
            while i < len && bytes[i] != b']' {
                i += 1;
            }
            if i < len {
                i += 1;
            }
            push_span(&mut out, "hl-attr", &code[start..i]);
            continue;
        }
        if bytes[i] == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-' || bytes[i] == b'_')
            {
                i += 1;
            }
            push_span(&mut out, "hl-ty", &code[start..i]);
            continue;
        }
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'%')
            {
                i += 1;
            }
            push_span(&mut out, "hl-num", &code[start..i]);
            continue;
        }
        let ch = code[i..].chars().next().unwrap();
        out.push_str(&html_escape(&code[i..i + ch.len_utf8()]));
        i += ch.len_utf8();
    }
    out
}

fn highlight_bash(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);
    for (idx, line) in code.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        if line.trim_start().starts_with('#') {
            push_span(&mut out, "hl-cm", line);
        } else {
            let bytes = line.as_bytes();
            let mut i = 0;
            let mut first_word = true;
            while i < bytes.len() {
                if bytes[i] == b'"' || bytes[i] == b'\'' {
                    let q = bytes[i];
                    let start = i;
                    i += 1;
                    while i < bytes.len() && bytes[i] != q {
                        i += 1;
                    }
                    if i < bytes.len() {
                        i += 1;
                    }
                    push_span(&mut out, "hl-str", &line[start..i]);
                    first_word = false;
                } else if bytes[i] == b'-' && (i == 0 || bytes[i - 1].is_ascii_whitespace()) {
                    let start = i;
                    while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    push_span(&mut out, "hl-attr", &line[start..i]);
                    first_word = false;
                } else if first_word && !bytes[i].is_ascii_whitespace() {
                    let start = i;
                    while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    push_span(&mut out, "hl-fn", &line[start..i]);
                    first_word = false;
                } else {
                    let ch = line[i..].chars().next().unwrap();
                    out.push_str(&html_escape(&line[i..i + ch.len_utf8()]));
                    i += ch.len_utf8();
                }
            }
        }
    }
    out
}

fn highlight_json(code: &str) -> String {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len * 2);
    let mut i = 0;

    while i < len {
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            push_span(&mut out, "hl-cm", &code[start..i]);
            continue;
        }
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            // Look ahead past whitespace for ':' to distinguish object key from string value
            let mut j = i;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            let cls = if j < len && bytes[j] == b':' {
                "hl-attr"
            } else {
                "hl-str"
            };
            push_span(&mut out, cls, &code[start..i]);
            continue;
        }
        if bytes[i].is_ascii_digit()
            || (bytes[i] == b'-' && i + 1 < len && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_digit()
                    || matches!(bytes[i], b'.' | b'e' | b'E' | b'+' | b'-'))
            {
                i += 1;
            }
            push_span(&mut out, "hl-num", &code[start..i]);
            continue;
        }
        if code[i..].starts_with("true")
            || code[i..].starts_with("false")
            || code[i..].starts_with("null")
        {
            let kw = if code[i..].starts_with("true") {
                "true"
            } else if code[i..].starts_with("false") {
                "false"
            } else {
                "null"
            };
            push_span(&mut out, "hl-kw", kw);
            i += kw.len();
            continue;
        }
        let ch = code[i..].chars().next().unwrap();
        out.push_str(&html_escape(&code[i..i + ch.len_utf8()]));
        i += ch.len_utf8();
    }

    out
}
