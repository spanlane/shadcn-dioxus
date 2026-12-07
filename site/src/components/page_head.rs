use dioxus::prelude::*;

use crate::docs_data::SITE_ORIGIN;

fn canonical_url(path: &str) -> String {
    if path.is_empty() || path == "/" {
        format!("{SITE_ORIGIN}/")
    } else if path.starts_with('/') {
        format!("{SITE_ORIGIN}{path}")
    } else {
        format!("{SITE_ORIGIN}/{path}")
    }
}

/// Manages per-route document `<title>`, `<meta>`, Open Graph, Twitter Card, and `<link rel="canonical">`
/// declaratively via keyed `document::Title`, `document::Meta`, and `document::Link`.
#[component]
pub fn PageHead(
    title: String,
    description: String,
    #[props(default)] canonical_path: Option<String>,
    #[props(default)] robots: Option<String>,
) -> Element {
    let canonical = canonical_path.as_deref().map(canonical_url);

    rsx! {
        document::Title { "{title}" }
        document::Meta { name: "description", content: description.clone() }
        document::Meta { property: "og:site_name", content: "shadcn-dioxus" }
        document::Meta { property: "og:type", content: "website" }
        document::Meta { property: "og:title", content: title.clone() }
        document::Meta { property: "og:description", content: description.clone() }
        if let Some(url) = canonical.clone() {
            document::Meta { property: "og:url", content: url }
        }
        document::Meta { name: "twitter:card", content: "summary" }
        document::Meta { name: "twitter:title", content: title.clone() }
        document::Meta { name: "twitter:description", content: description.clone() }
        if let Some(robots_val) = robots {
            document::Meta { name: "robots", content: robots_val }
        }
        if let Some(url) = canonical {
            document::Link { rel: "canonical", href: url }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::canonical_url;
    use crate::docs_data::SITE_ORIGIN;

    #[test]
    fn canonical_url_formats_root_and_nested_paths() {
        assert_eq!(canonical_url("/"), format!("{SITE_ORIGIN}/"));
        assert_eq!(canonical_url(""), format!("{SITE_ORIGIN}/"));
        assert_eq!(
            canonical_url("/docs/components/button"),
            format!("{SITE_ORIGIN}/docs/components/button")
        );
    }
}
