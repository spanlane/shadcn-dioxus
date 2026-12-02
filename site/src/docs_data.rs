#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocBlock {
    Html(&'static str),
    ComponentPreview {
        name: &'static str,
        description: Option<&'static str>,
    },
    ComponentSource {
        name: &'static str,
        title: Option<&'static str>,
    },
    Callout {
        kind: &'static str,
        html: &'static str,
    },
    Steps(&'static [DocBlock]),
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

pub const SITE_ORIGIN: &str = "https://shadcn-dioxus.com";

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

pub fn prev_next_for_path(path: &str) -> (Option<NavItem>, Option<NavItem>) {
    let normalized = path.trim_end_matches('/');
    let mut flat: Vec<NavItem> = Vec::new();
    for section in NAV_SECTIONS {
        for item in section.items {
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
        "/charts",
        "/charts/area",
        "/charts/bar",
        "/charts/line",
        "/charts/pie",
        "/charts/radar",
        "/charts/radial",
        "/charts/tooltip",
        "/examples",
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
            if let DocBlock::Steps(inner) = block {
                if contains_block(inner, predicate) {
                    return true;
                }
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
    }

    #[test]
    fn button_doc_parses_shortcodes_and_ignores_fenced_tags() {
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
            contains_block(button.blocks, &|b| matches!(b, DocBlock::Callout { .. })),
            "expected Callout block"
        );
        assert!(
            contains_block(button.blocks, &|b| matches!(b, DocBlock::Steps(_))),
            "expected Steps block"
        );
        assert!(
            !contains_block(button.blocks, &|b| matches!(
                b,
                DocBlock::ComponentPreview {
                    name: "ignored-in-fence",
                    ..
                }
            )),
            "shortcode inside fenced code block must not be emitted as DocBlock::ComponentPreview"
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

        for expected in [
            "/blocks",
            "/blocks/featured",
            "/blocks/dashboard",
            "/blocks/sidebar",
            "/blocks/login",
            "/blocks/signup",
            "/charts",
            "/charts/area",
            "/charts/bar",
            "/charts/line",
            "/charts/pie",
            "/charts/radar",
            "/charts/radial",
            "/charts/tooltip",
            "/examples",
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
    }

    #[test]
    fn search_index_includes_heading_keywords_and_toc_deduplicates_slugs() {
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

        let button = doc_by_slug("components/button").expect("button doc");
        let ids: Vec<&str> = button.toc.iter().map(|t| t.id).collect();
        assert!(
            ids.contains(&"notes") && ids.contains(&"notes-2"),
            "expected deduplicated TOC slugs `notes` and `notes-2`, got {ids:?}"
        );
    }
}
