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

/// Default registry style URL template (`{DEFAULT_SITE_ORIGIN}/r/styles/{style}/{name}.json`).
pub const DEFAULT_REGISTRY_STYLE_TEMPLATE: &str = site_url!("/r/styles/{style}/{name}.json");
