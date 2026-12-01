use schemars::schema_for;

use crate::config::ComponentsJson;
use crate::registry::{Registry, RegistryItem};

/// Generates the JSON Schema for `ComponentsJson` (`components.json`).
pub fn components_json_schema() -> serde_json::Value {
    serde_json::to_value(schema_for!(ComponentsJson))
        .expect("ComponentsJson schema serialization is infallible")
}

/// Generates the JSON Schema for `Registry` (`registry.json`).
pub fn registry_json_schema() -> serde_json::Value {
    serde_json::to_value(schema_for!(Registry))
        .expect("Registry schema serialization is infallible")
}

/// Generates the JSON Schema for `RegistryItem` (`registry-item.json`).
pub fn registry_item_json_schema() -> serde_json::Value {
    serde_json::to_value(schema_for!(RegistryItem))
        .expect("RegistryItem schema serialization is infallible")
}
