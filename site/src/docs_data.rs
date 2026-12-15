#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeTab {
    pub value: &'static str,
    pub label: &'static str,
    pub blocks: &'static [DocBlock],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocBlock {
    Html(&'static str),
    Paragraph(&'static str),
    Heading {
        level: u8,
        id: &'static str,
        html: &'static str,
    },
    CodeBlock {
        lang: &'static str,
        title: Option<&'static str>,
        show_line_numbers: bool,
        collapsible: bool,
        raw: &'static str,
        highlighted: &'static str,
    },
    CodeTabs {
        tabs: &'static [CodeTab],
    },
    StepHeading {
        id: &'static str,
        html: &'static str,
    },
    ComponentPreview {
        name: &'static str,
        description: &'static str,
        align: &'static str,
        hide_code: bool,
        chrome_less_on_mobile: bool,
        caption: Option<&'static str>,
        preview_class: Option<&'static str>,
        class: Option<&'static str>,
        direction: &'static str,
        preview_type: &'static str,
    },
    ComponentSource {
        name: &'static str,
        src: Option<&'static str>,
        title: &'static str,
        collapsible: bool,
        language: &'static str,
        max_lines: Option<usize>,
        class: Option<&'static str>,
    },
    Callout {
        kind: &'static str,
        title: Option<&'static str>,
        class: Option<&'static str>,
        icon: Option<&'static str>,
        blocks: &'static [DocBlock],
    },
    Steps {
        class: Option<&'static str>,
        blocks: &'static [DocBlock],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TocEntry {
    pub id: &'static str,
    pub text: &'static str,
    pub level: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocPage {
    pub slug: &'static str,
    pub path: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub section: &'static str,
    pub doc_url: Option<&'static str>,
    pub api_url: Option<&'static str>,
    pub blocks: &'static [DocBlock],
    pub toc: &'static [TocEntry],
    pub raw_md: &'static str,
    pub is_component: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavItem {
    pub title: &'static str,
    pub path: &'static str,
    pub section: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavSection {
    pub title: &'static str,
    pub items: &'static [NavItem],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchEntry {
    pub title: &'static str,
    pub path: &'static str,
    pub slug: &'static str,
    pub section: &'static str,
    pub description: &'static str,
    pub keywords: &'static [&'static str],
}

pub const SITE_ORIGIN: &str = shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN;

/// Paths marked with the "New" indicator badge in sidebar navigation and `/docs/components`.
/// Upstream `shadcn-ui` v4 and `shadcn-svelte` mark only `code-block` and `trace`, which are
/// deferred to Wave S-New per CP-DEC-10.
pub const PAGES_NEW: &[&str] = &[];

include!(concat!(env!("OUT_DIR"), "/docs_gen.rs"));

pub fn all_docs() -> &'static [DocPage] {
    ALL_DOCS
}

pub fn search_index() -> &'static [SearchEntry] {
    SEARCH_INDEX
}

pub fn doc_by_slug(slug: &str) -> Option<&'static DocPage> {
    let trimmed = slug.trim_matches('/');
    ALL_DOCS.iter().find(|doc| doc.slug == trimmed)
}

pub fn doc_by_path(path: &str) -> Option<&'static DocPage> {
    let normalized = path.trim_end_matches('/');
    ALL_DOCS.iter().find(|doc| doc.path == normalized)
}

pub fn component_docs() -> impl Iterator<Item = &'static DocPage> {
    ALL_DOCS.iter().filter(|doc| doc.is_component)
}

pub fn nav_sections() -> &'static [NavSection] {
    NAV_SECTIONS
}

fn prev_next_section_rank(title: &str) -> u8 {
    match title {
        "Components" => 0,
        "Get Started" => 1,
        "Installation" => 2,
        "Dark Mode" => 3,
        "Registry" => 4,
        _ => 5,
    }
}

pub fn prev_next_for_path(path: &str) -> (Option<NavItem>, Option<NavItem>) {
    let normalized = path.trim_end_matches('/');
    if normalized == "/docs/changelog" || normalized.starts_with("/docs/changelog/") {
        return (None, None);
    }

    let mut ordered_sections: Vec<&NavSection> = NAV_SECTIONS.iter().collect();
    ordered_sections.sort_by_key(|section| prev_next_section_rank(section.title));

    let mut flat: Vec<NavItem> = Vec::new();
    // Place Introduction ahead of the Components index to mirror DocsSidebar's top-level order.
    if let Some(intro) = doc_by_path("/docs/introduction") {
        flat.push(NavItem {
            title: intro.title,
            path: intro.path,
            section: intro.section,
            description: intro.description,
        });
    }

    for section in ordered_sections {
        if section.title == "Components"
            && !flat.iter().any(|existing| existing.path == "/docs/components")
        {
            flat.push(NavItem {
                title: "Components",
                path: "/docs/components",
                section: "Components",
                description: "Here you can find all the components available in the library.",
            });
        }
        for item in section.items {
            if item.path == "/docs/changelog" || item.path.starts_with("/docs/changelog/") {
                continue;
            }
            if !flat.iter().any(|existing| existing.path == item.path) {
                flat.push(*item);
            }
        }
    }
    let Some(idx) = flat.iter().position(|item| item.path == normalized) else {
        return (None, None);
    };
    let prev = if idx > 0 { Some(flat[idx - 1]) } else { None };
    let next = if idx + 1 < flat.len() {
        Some(flat[idx + 1])
    } else {
        None
    };
    (prev, next)
}

pub fn block_source(name: &str) -> Option<&'static str> {
    BLOCK_SOURCES
        .iter()
        .find_map(|(k, v)| (*k == name).then_some(*v))
}

pub fn highlighted_block_source(name: &str) -> Option<&'static str> {
    HIGHLIGHTED_BLOCK_SOURCES
        .iter()
        .find_map(|(k, v)| (*k == name).then_some(*v))
}

pub fn all_static_routes() -> Vec<String> {
    const WAVE_C3_ROUTES: &[&str] = &[
        "/blocks",
        "/blocks/featured",
        "/blocks/dashboard",
        "/blocks/sidebar",
        "/blocks/login",
        "/blocks/signup",
        "/charts/area",
        "/charts/bar",
        "/charts/line",
        "/charts/pie",
        "/charts/radar",
        "/charts/radial",
        "/charts/tooltip",
        "/examples/dashboard",
        "/examples/tasks",
        "/examples/playground",
        "/examples/authentication",
        "/examples/rtl",
        "/typeset",
    ];
    let mut routes = Vec::with_capacity(ALL_DOCS.len() + WAVE_C3_ROUTES.len() + BLOCK_SOURCES.len() + 5);
    routes.push("/".to_string());
    routes.push("/colors".to_string());
    routes.push("/create".to_string());
    routes.push("/docs/components".to_string());
    for route in WAVE_C3_ROUTES {
        routes.push((*route).to_string());
    }
    for (block_slug, _) in BLOCK_SOURCES {
        routes.push(format!("/view/nova/{block_slug}"));
    }
    for doc in ALL_DOCS {
        routes.push(doc.path.to_string());
    }
    routes.push("/404".to_string());
    routes
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn contains_block(blocks: &[DocBlock], predicate: &impl Fn(&DocBlock) -> bool) -> bool {
        for block in blocks {
            if predicate(block) {
                return true;
            }
            match block {
                DocBlock::Steps { blocks: inner, .. } | DocBlock::Callout { blocks: inner, .. } => {
                    if contains_block(inner, predicate) {
                        return true;
                    }
                }
                DocBlock::CodeTabs { tabs } => {
                    for tab in *tabs {
                        if contains_block(tab.blocks, predicate) {
                            return true;
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    #[test]
    fn nested_doc_slugs_resolve() {
        let web = doc_by_slug("installation/web").expect("installation/web doc should exist");
        assert_eq!(web.path, "/docs/installation/web");
        assert_eq!(web.section, "Installation");
        assert!(!web.is_component);

        let by_path = doc_by_path("/docs/installation/web").expect("doc_by_path should resolve");
        assert_eq!(by_path.slug, web.slug);

        let dark_web = doc_by_slug("dark-mode/web").expect("dark-mode/web doc should exist");
        assert_eq!(dark_web.path, "/docs/dark-mode/web");

        let reg = doc_by_slug("registry/getting-started")
            .expect("registry/getting-started doc should exist");
        assert_eq!(reg.path, "/docs/registry/getting-started");

        let rtl = doc_by_slug("rtl").expect("rtl doc should exist");
        assert_eq!(rtl.path, "/docs/rtl");
        assert_eq!(rtl.section, "Get Started");
        assert!(!rtl.is_component);
    }

    #[test]
    fn button_doc_parses_production_blocks() {
        let button = doc_by_slug("components/button").expect("components/button doc should exist");
        assert!(button.is_component);
        assert_eq!(button.path, "/docs/components/button");
        assert_eq!(button.section, "Components");

        assert!(
            contains_block(button.blocks, &|b| matches!(
                b,
                DocBlock::ComponentPreview {
                    name: "button-demo",
                    ..
                }
            )),
            "expected ComponentPreview(button-demo) block"
        );
        assert!(
            contains_block(button.blocks, &|b| matches!(
                b,
                DocBlock::ComponentSource { name: "button", .. }
            )),
            "expected ComponentSource(button) block"
        );
        assert!(
            contains_block(button.blocks, &|b| matches!(
                b,
                DocBlock::CodeTabs { tabs }
                    if tabs.iter().any(|t| t.value == "cli")
                        && tabs.iter().any(|t| t.value == "manual")
            )),
            "expected CodeTabs block with cli and manual tabs"
        );
        assert!(
            contains_block(button.blocks, &|b| matches!(
                b,
                DocBlock::CodeBlock { highlighted, .. } if highlighted.contains("<span data-line=\"\">")
            )),
            "expected CodeBlock with <span data-line=\"\"> lines"
        );
        assert!(
            contains_block(button.blocks, &|b| matches!(
                b,
                DocBlock::Steps { blocks: inner, .. }
                    if inner.iter().any(|sb| matches!(sb, DocBlock::StepHeading { .. }))
            )),
            "expected StepHeading inside Steps block"
        );
    }

    #[test]
    fn synthetic_fixture_covers_parser_and_highlighter_contracts() {
        let blocks = SYNTHETIC_FIXTURE_BLOCKS;

        // 1. Typed top-level Paragraph & Heading blocks (no display:contents wrapper)
        assert!(
            blocks.iter().any(|b| matches!(
                b,
                DocBlock::Paragraph(html) if html.contains("<strong>bold</strong>") && html.contains("<code>code</code>")
            )),
            "expected typed DocBlock::Paragraph"
        );
        assert!(
            blocks.iter().any(|b| matches!(
                b,
                DocBlock::Heading { level: 2, id: "overview", .. }
            )),
            "expected typed DocBlock::Heading"
        );

        // 2. Multi-line ComponentPreview with previewClassName (incl. `>`), className, direction, type, caption
        assert!(
            contains_block(blocks, &|b| matches!(
                b,
                DocBlock::ComponentPreview {
                    name: "sidebar-07",
                    preview_class: Some("h-auto [&>div]:max-w-xs"),
                    class: Some("mb-8 overflow-visible"),
                    direction: "rtl",
                    preview_type: "block",
                    caption: Some("Block preview caption."),
                    ..
                }
            )),
            "expected multi-line ComponentPreview with full CP-DEC-08 attributes"
        );

        // 3. ComponentSource with src, maxLines, className, and extension-based language inference
        assert!(
            contains_block(blocks, &|b| matches!(
                b,
                DocBlock::ComponentSource {
                    src: Some("crates/registry/src/hooks/use_mobile.rs"),
                    max_lines: Some(12),
                    class: Some("my-4"),
                    language: "rust",
                    ..
                }
            )),
            "expected ComponentSource with src, max_lines, class, rust inference"
        );
        assert!(
            contains_block(blocks, &|b| matches!(
                b,
                DocBlock::ComponentSource {
                    name: "use-mobile",
                    title: "styles/theme.css",
                    language: "css",
                    ..
                }
            )),
            "expected extension-based css language inference on ComponentSource"
        );

        // 4. Multi-line recursive Callout containing Paragraph + zsh CodeBlock
        assert!(
            contains_block(blocks, &|b| matches!(
                b,
                DocBlock::Callout {
                    kind: "warning",
                    title: Some("Nested Callout"),
                    class: Some("bg-amber-50"),
                    icon: Some("info"),
                    blocks: inner,
                } if inner.iter().any(|cb| matches!(cb, DocBlock::Paragraph(p) if p.contains("First paragraph inside callout")))
                    && inner.iter().any(|cb| matches!(cb, DocBlock::CodeBlock { lang: "zsh", raw, .. } if raw.contains("shadcn-dioxus add accordion")))
            )),
            "expected recursive multi-line Callout with nested Paragraph and zsh CodeBlock"
        );

        // 5. Steps preserves className and emits StepHeading directly followed by Paragraph (.steps > h3 + p)
        let steps_ok = blocks.iter().any(|b| match b {
            DocBlock::Steps {
                class: Some("mb-0 pt-2"),
                blocks: inner,
            } => {
                inner.windows(2).any(|pair| {
                    matches!(pair[0], DocBlock::StepHeading { id: "first-step-heading", .. })
                        && matches!(pair[1], DocBlock::Paragraph(p) if p.contains("Paragraph right after step heading"))
                }) && inner.iter().any(|sb| matches!(
                    sb,
                    DocBlock::StepHeading { id: "second-step-heading", .. }
                ))
            }
            _ => false,
        });
        assert!(
            steps_ok,
            "expected Steps with className and adjacent StepHeading + Paragraph sibling rhythm"
        );

        // 6. Shortcodes inside fenced code blocks must NOT be expanded
        assert!(
            !contains_block(blocks, &|b| matches!(
                b,
                DocBlock::ComponentPreview {
                    name: "ignored-in-fence",
                    ..
                }
            )),
            "shortcode inside fenced code block must not be emitted as DocBlock::ComponentPreview"
        );

        // 7. Rust raw string r#"..."#, {2} line highlight, and /dir="rtl"/ char highlight
        assert!(
            contains_block(blocks, &|b| matches!(
                b,
                DocBlock::CodeBlock {
                    lang: "rust",
                    show_line_numbers: true,
                    highlighted,
                    ..
                } if highlighted.contains("<span class=\"hl-str\">r#&quot;hello &quot;world&quot; [not-end]&quot;#</span>")
                    && highlighted.contains("data-highlighted-line=\"\"")
                    && highlighted.contains("<span data-highlighted-chars=\"\">dir=&quot;rtl&quot;</span>")
            )),
            "expected raw string tokenization, line highlight, and /pattern/ char highlight"
        );

        // 8. diff language highlighting
        assert!(
            contains_block(blocks, &|b| matches!(
                b,
                DocBlock::CodeBlock { lang: "diff", highlighted, .. }
                    if highlighted.contains("hl-cm")
                        && highlighted.contains("hl-attr")
                        && highlighted.contains("hl-diff-del")
                        && highlighted.contains("hl-diff-add")
            )),
            "expected diff highlighting classes (hl-cm, hl-attr, hl-diff-del, hl-diff-add)"
        );

        // 9. TOC slug deduplication verified on synthetic fixture (decoupled from button.md)
        let ids: Vec<&str> = SYNTHETIC_FIXTURE_TOC.iter().map(|t| t.id).collect();
        assert!(
            ids.contains(&"notes") && ids.contains(&"notes-2"),
            "expected deduplicated TOC slugs `notes` and `notes-2` in synthetic fixture, got {ids:?}"
        );
    }

    #[test]
    fn recursive_demo_key_mapping_and_sources() {
        let expected: &[(&str, Option<&str>)] = &[
            ("accordion_demo.rs", Some("accordion-demo")),
            ("forms_demo.rs", Some("forms-demo")),
            ("accordion/demo.rs", Some("accordion-demo")),
            ("accordion/basic.rs", Some("accordion-basic")),
            ("alert_dialog/small_media.rs", Some("alert-dialog-small-media")),
            ("accordion/mod.rs", None),
            ("README.md", None),
        ];
        assert_eq!(SYNTHETIC_DEMO_KEY_CASES, expected);
        assert!(
            demo_source("button-demo").is_some(),
            "demo_source emitted from build.rs should resolve button-demo"
        );
        assert!(
            highlighted_demo("button-demo").is_some(),
            "highlighted_demo emitted from build.rs should resolve button-demo"
        );
        assert!(
            component_source("use-mobile").is_some(),
            "hooks/use_mobile.rs should be indexed as use-mobile"
        );
    }

    #[test]
    fn static_routes_include_core_and_nested_paths() {
        let routes = all_static_routes();
        assert!(routes.iter().any(|r| r == "/"));
        assert!(routes.iter().any(|r| r == "/colors"));
        assert!(routes.iter().any(|r| r == "/create"));
        assert!(routes.iter().any(|r| r == "/docs/components"));
        assert!(routes.iter().any(|r| r == "/docs/installation/web"));
        assert!(routes.iter().any(|r| r == "/docs/components/button"));
        assert!(routes.iter().any(|r| r == "/404"));
        assert!(
            !routes.iter().any(|r| r == "/docs"),
            "/docs redirects at edge and must be excluded from static_routes"
        );
        assert!(
            !routes.iter().any(|r| r == "/examples"),
            "/examples redirects at edge and must be excluded from static_routes"
        );
        assert!(
            !routes.iter().any(|r| r == "/charts"),
            "/charts redirects at edge and must be excluded from static_routes"
        );

        for expected in [
            "/blocks",
            "/blocks/featured",
            "/blocks/dashboard",
            "/blocks/sidebar",
            "/blocks/login",
            "/blocks/signup",
            "/charts/area",
            "/charts/bar",
            "/charts/line",
            "/charts/pie",
            "/charts/radar",
            "/charts/radial",
            "/charts/tooltip",
            "/examples/dashboard",
            "/examples/tasks",
            "/examples/playground",
            "/examples/authentication",
            "/examples/rtl",
            "/typeset",
            "/view/nova/dashboard-01",
            "/view/nova/login-01",
            "/view/nova/login-02",
            "/view/nova/login-03",
            "/view/nova/login-04",
            "/view/nova/login-05",
            "/view/nova/signup-01",
            "/view/nova/signup-02",
            "/view/nova/signup-03",
            "/view/nova/signup-04",
            "/view/nova/signup-05",
            "/view/nova/sidebar-01",
            "/view/nova/sidebar-02",
            "/view/nova/sidebar-03",
            "/view/nova/sidebar-04",
            "/view/nova/sidebar-05",
            "/view/nova/sidebar-06",
            "/view/nova/sidebar-07",
        ] {
            assert!(
                routes.iter().any(|r| r == expected),
                "expected static route {expected}"
            );
        }
    }

    #[test]
    fn component_sources_and_public_artifacts_exist() {
        assert!(
            component_source("button").is_some(),
            "button component source should be indexed"
        );
        assert!(
            highlighted_component_source("button").is_some(),
            "highlighted button component source should be indexed"
        );
        assert!(
            block_source("dashboard-01").is_some(),
            "dashboard-01 block source should be indexed"
        );
        assert!(
            highlighted_block_source("dashboard-01").is_some(),
            "highlighted dashboard-01 block source should be indexed"
        );
        assert!(
            block_source("login-01").is_some(),
            "login-01 block source should be indexed"
        );
        assert!(
            !SHADCN_DIOXUS_VERSION.is_empty(),
            "SHADCN_DIOXUS_VERSION should be populated from ../Cargo.toml"
        );

        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let public_dir = manifest_dir.join("public");
        assert!(public_dir.join("llms.txt").exists());
        assert!(public_dir.join("search-index.json").exists());
        assert!(public_dir.join("sitemap.xml").exists());
        assert!(public_dir.join("robots.txt").exists());
        assert!(public_dir.join("docs/components/button.md").exists());
        assert!(public_dir.join("docs/components.md").exists());
        assert!(
            !COMPONENTS_INDEX_RAW_MD.is_empty(),
            "COMPONENTS_INDEX_RAW_MD should be non-empty"
        );
    }

    #[test]
    fn prev_next_includes_components_index_and_suppresses_changelog() {
        let (prev, next) = prev_next_for_path("/docs/components");
        assert!(
            prev.is_some(),
            "expected previous doc before /docs/components"
        );
        assert!(
            next.is_some(),
            "expected next doc (first component) after /docs/components"
        );
        assert_eq!(
            prev_next_for_path("/docs/changelog"),
            (None, None),
            "/docs/changelog must suppress prev/next pager"
        );
        for path in PAGES_NEW {
            assert!(
                doc_by_path(path).is_some(),
                "PAGES_NEW entry {path} must resolve to an existing doc"
            );
        }
    }

    #[test]
    fn component_docs_are_sorted_alphabetically_by_title() {
        let titles: Vec<String> = component_docs()
            .map(|doc| doc.title.to_ascii_lowercase())
            .collect();
        assert!(
            !titles.is_empty(),
            "expected component_docs() to be non-empty"
        );
        assert_eq!(
            titles[0], "accordion",
            "expected first component doc to start with accordion"
        );
        for pair in titles.windows(2) {
            assert!(
                pair[0] < pair[1],
                "component_docs() must be strictly sorted alphabetically by lowercase title: {:?} before {:?}",
                pair[0],
                pair[1]
            );
        }
    }

    #[test]
    fn search_index_includes_heading_keywords() {
        let idx = search_index();
        assert_eq!(idx.len(), all_docs().len());
        let button_entry = idx
            .iter()
            .find(|e| e.slug == "components/button")
            .expect("button search entry");
        assert!(
            button_entry
                .keywords
                .iter()
                .any(|k| k.eq_ignore_ascii_case("Installation")),
            "expected Installation heading keyword in search_index"
        );

        let (rtl_prev, rtl_next) = prev_next_for_path("/docs/rtl");
        assert!(
            rtl_prev.is_some() || rtl_next.is_some(),
            "expected /docs/rtl to participate in prev/next navigation"
        );
    }
}
