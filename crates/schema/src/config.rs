use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::SchemaError;

/// Menu surface color mode in `components.json`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum MenuColor {
    #[default]
    Default,
    Inverted,
    DefaultTranslucent,
    InvertedTranslucent,
}

/// Menu accent emphasis mode in `components.json`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum MenuAccent {
    #[default]
    Subtle,
    Bold,
}

/// Tailwind CSS configuration section of `components.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TailwindConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<String>,
    pub css: String,
    pub base_color: String,
    #[serde(default = "default_true")]
    pub css_variables: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

impl Default for TailwindConfig {
    fn default() -> Self {
        Self {
            config: None,
            css: "assets/tailwind.css".to_string(),
            base_color: "neutral".to_string(),
            css_variables: true,
            prefix: None,
        }
    }
}

/// Module/path aliases in `components.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Aliases {
    pub components: String,
    pub utils: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lib: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hooks: Option<String>,
    #[serde(default = "default_src_root", skip_serializing_if = "Option::is_none")]
    pub src_root: Option<String>,
}

impl Default for Aliases {
    fn default() -> Self {
        Self {
            components: "crate::components".to_string(),
            utils: "crate::lib::utils".to_string(),
            ui: Some("crate::components::ui".to_string()),
            lib: Some("crate::lib".to_string()),
            hooks: Some("crate::hooks".to_string()),
            src_root: default_src_root(),
        }
    }
}

/// A single registry entry in `components.json` `registries`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum RegistryConfigItem {
    /// Simple URL template string: `"https://example.com/r/{name}.json"`.
    Simple(String),
    /// Advanced registry configuration with query params and/or auth headers.
    Advanced {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        params: Option<BTreeMap<String, String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        headers: Option<BTreeMap<String, String>>,
    },
}

impl RegistryConfigItem {
    /// Returns the URL template for this registry entry.
    pub fn url(&self) -> &str {
        match self {
            Self::Simple(url) => url,
            Self::Advanced { url, .. } => url,
        }
    }

    /// Returns optional query parameters for this registry entry.
    pub fn params(&self) -> Option<&BTreeMap<String, String>> {
        match self {
            Self::Simple(_) => None,
            Self::Advanced { params, .. } => params.as_ref(),
        }
    }

    /// Returns optional HTTP headers for this registry entry.
    pub fn headers(&self) -> Option<&BTreeMap<String, String>> {
        match self {
            Self::Simple(_) => None,
            Self::Advanced { headers, .. } => headers.as_ref(),
        }
    }

    /// Validates that the registry URL template contains the `{name}` placeholder.
    pub fn validate(&self, registry_name: &str) -> Result<(), SchemaError> {
        let url = self.url();
        if !has_name_placeholder(url) {
            return Err(SchemaError::MissingNamePlaceholder {
                registry: registry_name.to_string(),
                url: url.to_string(),
            });
        }
        Ok(())
    }
}

/// Project-level `components.json` configuration schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ComponentsJson {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(default = "default_style")]
    pub style: String,
    pub tailwind: TailwindConfig,
    #[serde(
        default = "default_icon_library",
        skip_serializing_if = "Option::is_none"
    )]
    pub icon_library: Option<String>,
    #[serde(default)]
    pub rtl: bool,
    #[serde(default)]
    pub menu_color: MenuColor,
    #[serde(default)]
    pub menu_accent: MenuAccent,
    pub aliases: Aliases,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub registries: BTreeMap<String, RegistryConfigItem>,
}

impl Default for ComponentsJson {
    fn default() -> Self {
        Self {
            schema: None,
            style: default_style(),
            tailwind: TailwindConfig::default(),
            icon_library: default_icon_library(),
            rtl: false,
            menu_color: MenuColor::default(),
            menu_accent: MenuAccent::default(),
            aliases: Aliases::default(),
            registries: BTreeMap::new(),
        }
    }
}

impl ComponentsJson {
    /// Validates all configured registry namespaces and URL templates.
    pub fn validate(&self) -> Result<(), SchemaError> {
        for (namespace, item) in &self.registries {
            if !is_valid_namespace(namespace) {
                return Err(SchemaError::InvalidNamespace {
                    value: namespace.clone(),
                });
            }
            item.validate(namespace)?;
        }
        Ok(())
    }
}

/// Validates a registry namespace against `^@[A-Za-z0-9](?:[A-Za-z0-9-_]*[A-Za-z0-9])?$`.
pub fn is_valid_namespace(namespace: &str) -> bool {
    let Some(rest) = namespace.strip_prefix('@') else {
        return false;
    };
    let bytes = rest.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    if !bytes[0].is_ascii_alphanumeric() || !bytes[bytes.len() - 1].is_ascii_alphanumeric() {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Validates that a registry URL template contains the `{name}` placeholder.
pub fn has_name_placeholder(url: &str) -> bool {
    url.contains("{name}")
}

fn default_style() -> String {
    "nova".to_string()
}

fn default_icon_library() -> Option<String> {
    Some("lucide".to_string())
}

fn default_src_root() -> Option<String> {
    Some("src".to_string())
}

const fn default_true() -> bool {
    true
}
