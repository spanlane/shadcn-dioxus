/// Single source of truth for the default `shadcn-dioxus` site origin.
///
/// Updating this single literal propagates to [`DEFAULT_SITE_ORIGIN`] and all
/// derived registry/schema URL constants at compile time.
macro_rules! site_origin {
    () => {
        "https://shadcn-dioxus-site.gocoder7.workers.dev"
    };
}

macro_rules! site_url {
    ($path:literal) => {
        concat!(site_origin!(), $path)
    };
}

/// Default origin URL for the `shadcn-dioxus` site and registry.
pub const DEFAULT_SITE_ORIGIN: &str = site_origin!();

/// Default registry root URL (`{DEFAULT_SITE_ORIGIN}/r`).
pub const DEFAULT_REGISTRY_URL: &str = site_url!("/r");

/// JSON Schema URL for `registry.json`.
pub const REGISTRY_SCHEMA_URL: &str = site_url!("/schema/registry.json");

/// JSON Schema URL for `registry-item.json`.
pub const REGISTRY_ITEM_SCHEMA_URL: &str = site_url!("/schema/registry-item.json");

/// JSON Schema URL for `components.json`.
pub const COMPONENTS_SCHEMA_URL: &str = site_url!("/schema/components.json");

/// Single source of truth for the default `monoxus` documentation site origin.
macro_rules! monoxus_docs_origin {
    () => {
        "https://monoxus-site.gocoder7.workers.dev"
    };
}

/// Default origin URL for the `monoxus` headless primitive documentation site.
pub const DEFAULT_MONOXUS_DOCS_ORIGIN: &str = monoxus_docs_origin!();

/// Default registry style URL template (`{DEFAULT_SITE_ORIGIN}/r/styles/{style}/{name}.json`).
pub const DEFAULT_REGISTRY_STYLE_TEMPLATE: &str = site_url!("/r/styles/{style}/{name}.json");

#[cfg(test)]
mod tests {
    use super::DEFAULT_MONOXUS_DOCS_ORIGIN;

    #[test]
    fn default_monoxus_docs_origin_is_valid_https_without_trailing_slash() {
        assert!(!DEFAULT_MONOXUS_DOCS_ORIGIN.is_empty());
        assert!(DEFAULT_MONOXUS_DOCS_ORIGIN.starts_with("https://"));
        assert!(!DEFAULT_MONOXUS_DOCS_ORIGIN.ends_with('/'));
    }
}
