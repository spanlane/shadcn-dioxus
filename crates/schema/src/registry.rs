use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::SchemaError;

/// All 14 canonical `shadcn` registry item types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub enum RegistryItemType {
    #[serde(rename = "registry:lib")]
    RegistryLib,
    #[serde(rename = "registry:block")]
    RegistryBlock,
    #[serde(rename = "registry:component")]
    RegistryComponent,
    #[serde(rename = "registry:ui")]
    RegistryUi,
    #[serde(rename = "registry:hook")]
    RegistryHook,
    #[serde(rename = "registry:page")]
    RegistryPage,
    #[serde(rename = "registry:file")]
    RegistryFile,
    #[serde(rename = "registry:theme")]
    RegistryTheme,
    #[serde(rename = "registry:style")]
    RegistryStyle,
    #[serde(rename = "registry:item")]
    RegistryItem,
    #[serde(rename = "registry:base")]
    RegistryBase,
    #[serde(rename = "registry:font")]
    RegistryFont,
    #[serde(rename = "registry:example")]
    RegistryExample,
    #[serde(rename = "registry:internal")]
    RegistryInternal,
}

impl RegistryItemType {
    /// Returns the canonical `"registry:*"` string representation.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::RegistryLib => "registry:lib",
            Self::RegistryBlock => "registry:block",
            Self::RegistryComponent => "registry:component",
            Self::RegistryUi => "registry:ui",
            Self::RegistryHook => "registry:hook",
            Self::RegistryPage => "registry:page",
            Self::RegistryFile => "registry:file",
            Self::RegistryTheme => "registry:theme",
            Self::RegistryStyle => "registry:style",
            Self::RegistryItem => "registry:item",
            Self::RegistryBase => "registry:base",
            Self::RegistryFont => "registry:font",
            Self::RegistryExample => "registry:example",
            Self::RegistryInternal => "registry:internal",
        }
    }

    /// Returns `true` when files of this type must specify an explicit `target` path.
    pub const fn requires_target(&self) -> bool {
        matches!(self, Self::RegistryFile | Self::RegistryPage)
    }
}

/// A single file entry inside a `RegistryItem`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RegistryItemFile {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(rename = "type")]
    pub item_type: RegistryItemType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

impl RegistryItemFile {
    /// Enforces that `registry:file` and `registry:page` entries define `target`.
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.item_type.requires_target() && self.target.is_none() {
            return Err(SchemaError::InvalidRegistryItemFile {
                path: self.path.clone(),
                item_type: self.item_type.as_str().to_string(),
            });
        }
        Ok(())
    }
}

/// Optional Tailwind config patch carried by a `RegistryItem`.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RegistryItemTailwindConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<String>>,
}

/// Wrapper for `RegistryItem::tailwind`.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RegistryItemTailwind {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<RegistryItemTailwindConfig>,
}

/// CSS custom properties grouped by `theme`, `light`, and `dark`.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RegistryItemCssVars {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark: Option<BTreeMap<String, String>>,
}

/// Element inside a CSS value array (`string | Record<string, string>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum CssArrayItem {
    String(String),
    Map(BTreeMap<String, String>),
}

/// Recursive CSS property tree value (`string | array | nested map`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum CssValue {
    String(String),
    Array(Vec<CssArrayItem>),
    Map(BTreeMap<String, CssValue>),
}

/// Recursive CSS tree attached to a `RegistryItem`.
pub type CssTree = BTreeMap<String, CssValue>;

/// Font metadata specification for `registry:font` items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FontSpec {
    pub family: String,
    pub provider: String,
    pub import: String,
    pub variable: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subsets: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependency: Option<String>,
}

/// Structured Cargo dependency entry for a `RegistryItem`, supporting feature flags,
/// `default-features = false`, and platform target `cfg(...)` tables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CargoDependency {
    pub name: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_features: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

/// A single item in a `shadcn` registry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegistryItem {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: RegistryItemType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev_dependencies: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cargo_dependencies: Option<Vec<CargoDependency>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registry_dependencies: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<RegistryItemFile>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tailwind: Option<RegistryItemTailwind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css_vars: Option<RegistryItemCssVars>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css: Option<CssTree>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_vars: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    /// Required when `item_type == RegistryItemType::RegistryFont`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<FontSpec>,
    /// Optional partial `components.json` patch for `registry:base` items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<serde_json::Value>,
}

impl RegistryItem {
    /// Creates a minimal `RegistryItem` with required `name` and `item_type`.
    pub fn new(name: impl Into<String>, item_type: RegistryItemType) -> Self {
        Self {
            schema: None,
            extends: None,
            name: name.into(),
            item_type,
            title: None,
            author: None,
            description: None,
            dependencies: None,
            dev_dependencies: None,
            cargo_dependencies: None,
            registry_dependencies: None,
            files: None,
            tailwind: None,
            css_vars: None,
            css: None,
            env_vars: None,
            meta: None,
            docs: None,
            categories: None,
            font: None,
            config: None,
        }
    }

    /// Validates item-level invariants (`author`, `registry:font`, and all `files`).
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.author.as_deref().is_some_and(|a| a.chars().count() < 2) {
            return Err(SchemaError::AuthorTooShort {
                item: self.name.clone(),
            });
        }

        if self.item_type == RegistryItemType::RegistryFont {
            let Some(font) = &self.font else {
                return Err(SchemaError::MissingFontSpec {
                    item: self.name.clone(),
                });
            };
            if font.provider != "google" {
                return Err(SchemaError::InvalidFontProvider {
                    item: self.name.clone(),
                    provider: font.provider.clone(),
                });
            }
        }

        if let Some(files) = &self.files {
            for file in files {
                file.validate()?;
            }
        }

        Ok(())
    }

    /// Returns `true` if this item is framework-agnostic (universal).
    pub fn is_universal(&self) -> bool {
        if !matches!(
            self.item_type,
            RegistryItemType::RegistryItem | RegistryItemType::RegistryFile
        ) {
            return false;
        }

        self.files.as_deref().unwrap_or(&[]).iter().all(|file| {
            file.target.as_deref().is_some_and(|t| !t.is_empty())
                && matches!(
                    file.item_type,
                    RegistryItemType::RegistryFile | RegistryItemType::RegistryItem
                )
        })
    }
}

/// Pagination metadata returned by registries supporting dynamic search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegistryPagination {
    pub total: usize,
    pub offset: usize,
    pub limit: usize,
    pub has_more: bool,
}

/// Top-level `registry.json` catalog schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Registry {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub name: String,
    pub homepage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<String>>,
    #[serde(default)]
    pub items: Vec<RegistryItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pagination: Option<RegistryPagination>,
}

impl Registry {
    /// Validates all items in the registry.
    pub fn validate(&self) -> Result<(), SchemaError> {
        for item in &self.items {
            item.validate()?;
        }
        Ok(())
    }
}

/// A single item returned from registry search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultItem {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub registry: String,
    pub add_command_argument: String,
}

/// Per-registry failure recorded when a multi-registry search tolerates errors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultError {
    pub registry: String,
    pub message: String,
}

/// Paginated search results across one or more registries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub pagination: RegistryPagination,
    pub items: Vec<SearchResultItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<SearchResultError>>,
}
