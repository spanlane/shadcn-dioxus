use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{Value, json};
use shadcn_dioxus_schema::{
    ComponentsJson, ItemAddress, RegistryItem, RegistryItemType, SchemaError, is_valid_namespace,
    resolve_github_registry_source, resolve_item_address, validate_registry_config,
};

use crate::config::{COMPONENTS_JSON_FILENAME, load_config, load_config_or_shadow};
use crate::fetcher::RegistryClient;
use crate::mcp::protocol::{LogLevel, tool_text_result};

pub const REGISTRY_LOGGER: &str = "shadcn-dioxus.registry";

/// All 12 searchable registry item types (matching upstream `SEARCHABLE_TYPES`,
/// excluding `example` and `internal`).
pub const SEARCHABLE_TYPES: &[&str] = &[
    "lib",
    "block",
    "component",
    "ui",
    "hook",
    "page",
    "file",
    "theme",
    "style",
    "item",
    "base",
    "font",
];

/// Execution context for MCP tool invocations.
#[derive(Debug, Clone)]
pub struct ToolContext {
    pub cwd: PathBuf,
    pub registry_override: Option<String>,
    pub proxy: Option<String>,
    pub env_overrides: Option<BTreeMap<String, String>>,
}

impl ToolContext {
    fn lookup_env(&self, key: &str) -> Option<String> {
        if let Some(overrides) = &self.env_overrides
            && let Some(val) = overrides.get(key) {
                return Some(val.clone());
            }
        std::env::var(key).ok()
    }

    fn make_client(&self, config: ComponentsJson) -> RegistryClient {
        let client = RegistryClient::new(
            &self.cwd,
            config,
            self.registry_override.clone(),
            self.proxy.clone(),
        );
        match &self.env_overrides {
            Some(overrides) => client.with_env_overrides(overrides.clone()),
            None => client,
        }
    }
}

/// Returns the MCP `tools/list` definitions for all 7 upstream tools.
pub fn list_tools() -> Vec<Value> {
    let searchable_list = SEARCHABLE_TYPES.join(", ");
    vec![
        json!({
            "name": "get_project_registries",
            "description": "Get configured registry names from components.json - Returns guidance if no components.json exists",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        }),
        json!({
            "name": "list_items_in_registries",
            "description": "List items from registries configured in components.json or specified explicitly",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "registries": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Array of registry names to list (e.g., ['@shadcn', '@acme']). Omit to list from every registry configured in components.json."
                    },
                    "types": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": format!("Filter by item type. One of: {searchable_list}.")
                    },
                    "limit": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "Maximum number of items to return (defaults to 100; use 0 for no limit)"
                    },
                    "offset": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "Number of items to skip for pagination"
                    }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "search_items_in_registries",
            "description": "Search for components in registries using fuzzy/substring matching. After finding an item, use get_item_examples_from_registries to see usage examples.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "registries": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Array of registry names to search (e.g., ['@shadcn', '@acme']). Omit to search every registry configured in components.json."
                    },
                    "query": {
                        "type": "string",
                        "description": "Search query string for fuzzy/substring matching against item names, titles, descriptions, and categories"
                    },
                    "types": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": format!("Filter by item type. One of: {searchable_list}.")
                    },
                    "limit": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "Maximum number of items to return (defaults to 100; use 0 for no limit)"
                    },
                    "offset": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "Number of items to skip for pagination"
                    }
                },
                "required": ["query"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "view_items_in_registries",
            "description": "View detailed information about specific registry items including metadata, dependencies, and source files. For usage examples, use get_item_examples_from_registries instead.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "items": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Array of item names with optional registry prefix (e.g., ['@shadcn/button', '@shadcn/card'])"
                    }
                },
                "required": ["items"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "get_item_examples_from_registries",
            "description": "Find usage examples and demos with their complete code. Search for patterns like 'button-demo', 'button example', 'card-demo', etc.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "registries": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Array of registry names to search (e.g., ['@shadcn', '@acme']). Omit to search every registry configured in components.json."
                    },
                    "query": {
                        "type": "string",
                        "description": "Search query for examples (e.g., 'button-demo', 'button example', 'card-demo')"
                    }
                },
                "required": ["query"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "get_add_command_for_items",
            "description": "Get the shadcn-dioxus CLI add command for specific items in a registry.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "items": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Array of items to get the add command for (e.g., ['@shadcn/button', '@shadcn/card'])"
                    }
                },
                "required": ["items"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "get_audit_checklist",
            "description": "After creating new components or generating new code files, use this tool for a quick Dioxus/Rust checklist to verify that everything is working as expected.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        }),
    ]
}

/// Dispatches an MCP `tools/call` invocation and returns the MCP tool result JSON object.
pub fn call_tool(
    ctx: &ToolContext,
    name: &str,
    arguments: Value,
    log: &mut dyn FnMut(LogLevel, &str, Value),
) -> Value {
    match name {
        "get_project_registries" => tool_get_project_registries(ctx),
        "list_items_in_registries" => tool_list_items_in_registries(ctx, &arguments, log),
        "search_items_in_registries" => tool_search_items_in_registries(ctx, &arguments, log),
        "view_items_in_registries" => tool_view_items_in_registries(ctx, &arguments, log),
        "get_item_examples_from_registries" => {
            tool_get_item_examples_from_registries(ctx, &arguments, log)
        }
        "get_add_command_for_items" => tool_get_add_command_for_items(&arguments),
        "get_audit_checklist" => tool_get_audit_checklist(),
        other => tool_text_result(format!("Error: Tool `{other}` not found"), true),
    }
}

fn tool_get_project_registries(ctx: &ToolContext) -> Value {
    let config_path = ctx.cwd.join(COMPONENTS_JSON_FILENAME);
    if !config_path.exists() {
        return tool_text_result(
            "No components.json found or no registries configured.\n\n\
             To fix this:\n\
             1. Use the `shadcn-dioxus init` command to create a components.json file\n\
             2. Or manually create components.json with a registries section",
            false,
        );
    }

    let config = match load_config(&ctx.cwd) {
        Ok(cfg) => cfg,
        Err(err) => return tool_text_result(format!("Error loading components.json: {err:#}"), true),
    };

    let registries = configured_registries(&config);
    let list_lines: String = registries
        .iter()
        .map(|r| format!("- {r}"))
        .collect::<Vec<_>>()
        .join("\n");

    let text = format!(
        "The following registries are configured in the current project:\n\n\
         {list_lines}\n\n\
         You can search items in a registry or view a specific item by running:\n\
         `shadcn-dioxus search @name-of-registry` or `shadcn-dioxus view @name-of-registry/<item>`\n\n\
         For example: `shadcn-dioxus search @shadcn` or `shadcn-dioxus view @shadcn/button`."
    );

    tool_text_result(text, false)
}

fn tool_list_items_in_registries(
    ctx: &ToolContext,
    args: &Value,
    log: &mut dyn FnMut(LogLevel, &str, Value),
) -> Value {
    let registries_arg = match extract_optional_string_array(args, "registries") {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };
    let types_arg = match extract_optional_string_array(args, "types") {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };
    let limit = match extract_optional_usize(args, "limit") {
        Ok(v) => v.unwrap_or(100),
        Err(msg) => return tool_text_result(msg, true),
    };
    let offset = match extract_optional_usize(args, "offset") {
        Ok(v) => v.unwrap_or(0),
        Err(msg) => return tool_text_result(msg, true),
    };

    let type_filter = match parse_type_filters(types_arg.as_deref()) {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };

    let (config, _) = match load_config_or_shadow(&ctx.cwd) {
        Ok(c) => c,
        Err(err) => return tool_text_result(format!("Error loading components.json: {err:#}"), true),
    };

    let list_all = registries_arg.as_ref().is_none_or(Vec::is_empty);
    let registries = match registries_arg {
        Some(list) if !list.is_empty() => list,
        _ => configured_registries(&config),
    };

    if registries.is_empty() {
        return tool_text_result(
            "No registries are configured. Add registries to components.json (use get_project_registries to inspect) or pass them explicitly.",
            false,
        );
    }

    let continue_on_error = list_all || registries.len() > 1;
    let (catalog_entries, skipped) = match fetch_multi_registry_catalogs(
        ctx,
        &config,
        &registries,
        continue_on_error,
        log,
    ) {
        Ok(res) => res,
        Err(err_msg) => return tool_text_result(err_msg, true),
    };

    let filtered: Vec<CatalogEntry> = catalog_entries
        .into_iter()
        .filter(|entry| matches_type_filter(entry.item.item_type, type_filter.as_deref()))
        .collect();

    let skipped_note = format_skipped_registries(&skipped);
    if filtered.is_empty() {
        return tool_text_result(
            format!(
                "No items found in registries {}.{skipped_note}",
                registries.join(", ")
            ),
            false,
        );
    }

    let output = format_paginated_items(&filtered, None, &registries, offset, limit);
    tool_text_result(format!("{output}{skipped_note}"), false)
}

fn tool_search_items_in_registries(
    ctx: &ToolContext,
    args: &Value,
    log: &mut dyn FnMut(LogLevel, &str, Value),
) -> Value {
    let query = match extract_required_string(args, "query") {
        Ok(q) => q,
        Err(msg) => return tool_text_result(msg, true),
    };
    let registries_arg = match extract_optional_string_array(args, "registries") {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };
    let types_arg = match extract_optional_string_array(args, "types") {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };
    let limit = match extract_optional_usize(args, "limit") {
        Ok(v) => v.unwrap_or(100),
        Err(msg) => return tool_text_result(msg, true),
    };
    let offset = match extract_optional_usize(args, "offset") {
        Ok(v) => v.unwrap_or(0),
        Err(msg) => return tool_text_result(msg, true),
    };

    let type_filter = match parse_type_filters(types_arg.as_deref()) {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };

    let (config, _) = match load_config_or_shadow(&ctx.cwd) {
        Ok(c) => c,
        Err(err) => return tool_text_result(format!("Error loading components.json: {err:#}"), true),
    };

    let search_all = registries_arg.as_ref().is_none_or(Vec::is_empty);
    let registries = match registries_arg {
        Some(list) if !list.is_empty() => list,
        _ => configured_registries(&config),
    };

    if registries.is_empty() {
        return tool_text_result(
            "No registries are configured. Add registries to components.json (use get_project_registries to inspect) or pass them explicitly.",
            false,
        );
    }

    let continue_on_error = search_all || registries.len() > 1;
    let (catalog_entries, skipped) = match fetch_multi_registry_catalogs(
        ctx,
        &config,
        &registries,
        continue_on_error,
        log,
    ) {
        Ok(res) => res,
        Err(err_msg) => return tool_text_result(err_msg, true),
    };

    let mut scored: Vec<(u8, usize, CatalogEntry)> = catalog_entries
        .into_iter()
        .enumerate()
        .filter(|(_, entry)| matches_type_filter(entry.item.item_type, type_filter.as_deref()))
        .filter_map(|(idx, entry)| {
            score_item_match(&entry.item, &query).map(|score| (score, idx, entry))
        })
        .collect();

    scored.sort_by_key(|(score, idx, _)| (*score, *idx));
    let matched: Vec<CatalogEntry> = scored.into_iter().map(|(_, _, entry)| entry).collect();

    let skipped_note = format_skipped_registries(&skipped);
    if matched.is_empty() {
        return tool_text_result(
            format!(
                "No items found matching \"{query}\" in registries {}. Try searching with a different query or registry.{skipped_note}",
                registries.join(", ")
            ),
            false,
        );
    }

    let output = format_paginated_items(&matched, Some(&query), &registries, offset, limit);
    tool_text_result(format!("{output}{skipped_note}"), false)
}

fn tool_view_items_in_registries(
    ctx: &ToolContext,
    args: &Value,
    log: &mut dyn FnMut(LogLevel, &str, Value),
) -> Value {
    let items_arg = match extract_required_string_array(args, "items") {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };

    if items_arg.is_empty() {
        return tool_text_result(
            "Invalid input parameters: `items` must contain at least one item name.",
            true,
        );
    }

    let (config, _) = match load_config_or_shadow(&ctx.cwd) {
        Ok(c) => c,
        Err(err) => return tool_text_result(format!("Error loading components.json: {err:#}"), true),
    };

    let mut client = ctx.make_client(config.clone());
    let mut resolved_items: Vec<RegistryItem> = Vec::with_capacity(items_arg.len());

    for specifier in &items_arg {
        if let Ok(ItemAddress::Namespace { namespace, .. }) = resolve_item_address(specifier) {
            if let Some(reg_cfg) = config.registries.get(&namespace)
                && let Err(err) =
                    validate_registry_config(&namespace, reg_cfg, |k| ctx.lookup_env(k))
                {
                    emit_registry_validation_log(log, LogLevel::Error, &namespace, &err);
                    return tool_text_result(format!("Error: {err}"), true);
                }
        } else if let Ok(ItemAddress::GitHub { .. }) = resolve_item_address(specifier) {
            maybe_emit_github_token_notice(ctx, log);
        }

        match client.fetch_item(specifier) {
            Ok((item, _)) => resolved_items.push(item),
            Err(err) => {
                log(
                    LogLevel::Error,
                    REGISTRY_LOGGER,
                    json!({
                        "item": specifier,
                        "message": format!("{err:#}"),
                    }),
                );
                return tool_text_result(format!("Error fetching `{specifier}`: {err:#}"), true);
            }
        }
    }

    if resolved_items.is_empty() {
        return tool_text_result(
            format!(
                "No items found for: {}\n\nMake sure the item names are correct and include the registry prefix (e.g., @shadcn/button).",
                items_arg.join(", ")
            ),
            false,
        );
    }

    let formatted: Vec<String> = resolved_items.iter().map(format_registry_item).collect();
    tool_text_result(
        format!("Item Details:\n\n{}", formatted.join("\n\n---\n\n")),
        false,
    )
}

fn tool_get_item_examples_from_registries(
    ctx: &ToolContext,
    args: &Value,
    log: &mut dyn FnMut(LogLevel, &str, Value),
) -> Value {
    let query = match extract_required_string(args, "query") {
        Ok(q) => q,
        Err(msg) => return tool_text_result(msg, true),
    };
    let registries_arg = match extract_optional_string_array(args, "registries") {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };

    let (config, _) = match load_config_or_shadow(&ctx.cwd) {
        Ok(c) => c,
        Err(err) => return tool_text_result(format!("Error loading components.json: {err:#}"), true),
    };

    let search_all = registries_arg.as_ref().is_none_or(Vec::is_empty);
    let registries = match registries_arg {
        Some(list) if !list.is_empty() => list,
        _ => configured_registries(&config),
    };

    if registries.is_empty() {
        return tool_text_result(
            "No registries are configured. Add registries to components.json (use get_project_registries to inspect) or pass them explicitly.",
            false,
        );
    }

    let continue_on_error = search_all || registries.len() > 1;
    let (catalog_entries, skipped) = match fetch_multi_registry_catalogs(
        ctx,
        &config,
        &registries,
        continue_on_error,
        log,
    ) {
        Ok(res) => res,
        Err(err_msg) => return tool_text_result(err_msg, true),
    };

    // Include `registry:example` items (and all other non-internal items), prioritizing examples.
    let mut scored: Vec<(u8, u8, usize, CatalogEntry)> = catalog_entries
        .into_iter()
        .enumerate()
        .filter(|(_, entry)| entry.item.item_type != RegistryItemType::RegistryInternal)
        .filter_map(|(idx, entry)| {
            score_item_match(&entry.item, &query).map(|score| {
                let example_priority = if entry.item.item_type == RegistryItemType::RegistryExample {
                    0
                } else {
                    1
                };
                (example_priority, score, idx, entry)
            })
        })
        .collect();

    scored.sort_by_key(|(ex, score, idx, _)| (*ex, *score, *idx));
    let skipped_note = format_skipped_registries(&skipped);

    if scored.is_empty() {
        return tool_text_result(
            format!(
                "No examples found for query \"{query}\".\n\n\
                 Try searching with patterns like:\n\
                 - \"button-demo\" for button examples\n\
                 - \"button demo\" or \"button example\"\n\
                 - Component name followed by \"-demo\" or \"example\"\n\n\
                 You can also:\n\
                 1. Use search_items_in_registries to find all items matching your query\n\
                 2. View the main component with view_items_in_registries for inline usage documentation{skipped_note}"
            ),
            false,
        );
    }

    let mut client = ctx.make_client(config);
    let mut full_items: Vec<RegistryItem> = Vec::with_capacity(scored.len());
    for (_, _, _, entry) in scored {
        match client.fetch_item(&entry.add_command_argument) {
            Ok((full_item, _)) => full_items.push(full_item),
            Err(err) => {
                log(
                    LogLevel::Warning,
                    REGISTRY_LOGGER,
                    json!({
                        "item": entry.add_command_argument,
                        "message": format!("failed to fetch full example payload; using catalog entry: {err:#}"),
                    }),
                );
                full_items.push(entry.item);
            }
        }
    }

    let rendered = format_item_examples(&full_items, &query);
    tool_text_result(format!("{rendered}{skipped_note}"), false)
}

fn tool_get_add_command_for_items(args: &Value) -> Value {
    let items = match extract_required_string_array(args, "items") {
        Ok(v) => v,
        Err(msg) => return tool_text_result(msg, true),
    };

    let cleaned: Vec<&str> = items
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    if cleaned.is_empty() {
        return tool_text_result(
            "Invalid input parameters: `items` must contain at least one non-empty item name.",
            true,
        );
    }

    tool_text_result(format!("shadcn-dioxus add {}", cleaned.join(" ")), false)
}

fn tool_get_audit_checklist() -> Value {
    tool_text_result(
        "## Component Audit Checklist\n\n\
         After adding or generating Dioxus components, check the following common issues:\n\n\
         - [ ] Ensure Rust module declarations (`pub mod ...;`) and `use` imports match your `components.json` aliases (`crate::components::ui::*`, `crate::lib::utils::cn`)\n\
         - [ ] Verify all required crates and features are present in `Cargo.toml` (e.g., `dioxus`, `monoxus`, `tw_merge`)\n\
         - [ ] Run `cargo check` and `cargo clippy` to catch type, lifetime, or prop errors\n\
         - [ ] Confirm Tailwind CSS v4 tokens and `@theme inline` custom properties are configured in your stylesheet\n\
         - [ ] Verify rendering and interactions across dual hosts (Web via `dx serve` and Native Blitz if enabled)",
        false,
    )
}

struct CatalogEntry {
    registry: String,
    add_command_argument: String,
    item: RegistryItem,
}

struct SkippedRegistry {
    registry: String,
    message: String,
}

fn configured_registries(config: &ComponentsJson) -> Vec<String> {
    let mut out = vec!["@shadcn".to_string()];
    for key in config.registries.keys() {
        if key != "@shadcn" {
            out.push(key.clone());
        }
    }
    out
}

fn fetch_multi_registry_catalogs(
    ctx: &ToolContext,
    config: &ComponentsJson,
    registries: &[String],
    continue_on_error: bool,
    log: &mut dyn FnMut(LogLevel, &str, Value),
) -> Result<(Vec<CatalogEntry>, Vec<SkippedRegistry>), String> {
    let mut client = ctx.make_client(config.clone());
    let mut entries = Vec::new();
    let mut skipped = Vec::new();

    for reg in registries {
        let log_level = if continue_on_error {
            LogLevel::Warning
        } else {
            LogLevel::Error
        };

        // Pre-validate configured namespace env vars so missing `${ENV_VAR}` diagnostics
        // are always emitted via MCP `notifications/message`.
        if is_valid_namespace(reg) {
            if let Some(reg_cfg) = config.registries.get(reg)
                && let Err(err) = validate_registry_config(reg, reg_cfg, |k| ctx.lookup_env(k)) {
                    emit_registry_validation_log(log, log_level, reg, &err);
                    let message = err.to_string();
                    if continue_on_error {
                        skipped.push(SkippedRegistry {
                            registry: reg.clone(),
                            message,
                        });
                        continue;
                    }
                    return Err(format!("Error loading registry `{reg}`: {message}"));
                }
        } else if matches!(resolve_github_registry_source(reg), Ok(Some(_))) {
            maybe_emit_github_token_notice(ctx, log);
        }

        let spec = if reg == "@shadcn" && !config.registries.contains_key("@shadcn") {
            None
        } else {
            Some(reg.as_str())
        };

        match client.fetch_catalog(spec) {
            Ok(catalog) => {
                for item in catalog {
                    let add_command_argument = if is_valid_namespace(reg) && reg != "@shadcn" {
                        format!("{reg}/{}", item.name)
                    } else {
                        item.name.clone()
                    };
                    entries.push(CatalogEntry {
                        registry: reg.clone(),
                        add_command_argument,
                        item,
                    });
                }
            }
            Err(err) => {
                let message = format!("{err:#}");
                log(
                    log_level,
                    REGISTRY_LOGGER,
                    json!({
                        "registry": reg,
                        "message": message,
                    }),
                );
                if continue_on_error {
                    skipped.push(SkippedRegistry {
                        registry: reg.clone(),
                        message,
                    });
                } else {
                    return Err(format!("Error loading registry `{reg}`: {message}"));
                }
            }
        }
    }

    Ok((entries, skipped))
}

fn emit_registry_validation_log(
    log: &mut dyn FnMut(LogLevel, &str, Value),
    level: LogLevel,
    registry: &str,
    err: &SchemaError,
) {
    match err {
        SchemaError::MissingEnvVars {
            registry: reg,
            missing,
        } => {
            log(
                level,
                REGISTRY_LOGGER,
                json!({
                    "registry": reg,
                    "missingEnvVars": missing,
                    "message": format!(
                        "Registry `{reg}` requires missing environment variable(s): {}",
                        missing.join(", ")
                    ),
                }),
            );
        }
        other => {
            log(
                level,
                REGISTRY_LOGGER,
                json!({
                    "registry": registry,
                    "message": other.to_string(),
                }),
            );
        }
    }
}

fn maybe_emit_github_token_notice(
    ctx: &ToolContext,
    log: &mut dyn FnMut(LogLevel, &str, Value),
) {
    let has_token = ctx
        .lookup_env("GITHUB_TOKEN")
        .is_some_and(|t| !t.trim().is_empty());
    if !has_token {
        log(
            LogLevel::Info,
            REGISTRY_LOGGER,
            json!("GITHUB_TOKEN is not set; GitHub registry requests may be rate-limited."),
        );
    }
}

fn is_searchable_type(ty: RegistryItemType) -> bool {
    !matches!(
        ty,
        RegistryItemType::RegistryExample | RegistryItemType::RegistryInternal
    )
}

fn parse_searchable_type(raw: &str) -> Option<RegistryItemType> {
    let trimmed = raw.trim();
    let short = trimmed.strip_prefix("registry:").unwrap_or(trimmed);
    match short {
        "lib" => Some(RegistryItemType::RegistryLib),
        "block" => Some(RegistryItemType::RegistryBlock),
        "component" => Some(RegistryItemType::RegistryComponent),
        "ui" => Some(RegistryItemType::RegistryUi),
        "hook" => Some(RegistryItemType::RegistryHook),
        "page" => Some(RegistryItemType::RegistryPage),
        "file" => Some(RegistryItemType::RegistryFile),
        "theme" => Some(RegistryItemType::RegistryTheme),
        "style" => Some(RegistryItemType::RegistryStyle),
        "item" => Some(RegistryItemType::RegistryItem),
        "base" => Some(RegistryItemType::RegistryBase),
        "font" => Some(RegistryItemType::RegistryFont),
        _ => None,
    }
}

fn parse_type_filters(types: Option<&[String]>) -> Result<Option<Vec<RegistryItemType>>, String> {
    let Some(list) = types else {
        return Ok(None);
    };
    if list.is_empty() {
        return Ok(None);
    }

    let mut parsed = Vec::with_capacity(list.len());
    let mut unknown = Vec::new();
    for raw in list {
        match parse_searchable_type(raw) {
            Some(ty) => parsed.push(ty),
            None => unknown.push(raw.clone()),
        }
    }

    if !unknown.is_empty() {
        let plural = if unknown.len() == 1 { "" } else { "s" };
        return Err(format!(
            "Unknown type{plural}: {}. Valid types: {}.",
            unknown.join(", "),
            SEARCHABLE_TYPES.join(", ")
        ));
    }

    Ok(Some(parsed))
}

fn matches_type_filter(ty: RegistryItemType, filter: Option<&[RegistryItemType]>) -> bool {
    match filter {
        Some(allowed) => allowed.contains(&ty),
        None => is_searchable_type(ty),
    }
}

fn score_item_match(item: &RegistryItem, raw_query: &str) -> Option<u8> {
    let query = raw_query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return Some(0);
    }

    let name = item.name.to_ascii_lowercase();
    let title = item
        .title
        .as_deref()
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let description = item
        .description
        .as_deref()
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let categories = item
        .categories
        .as_deref()
        .map(|cats| {
            cats.iter()
                .map(|c| c.to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();

    if name == query {
        return Some(0);
    }
    if name.starts_with(&query) {
        return Some(1);
    }
    if name.contains(&query) {
        return Some(2);
    }
    if title.contains(&query) || categories.contains(&query) {
        return Some(3);
    }
    if description.contains(&query) {
        return Some(4);
    }

    // Multi-token match across all searchable fields (handling hyphens/spaces interchangeably).
    let combined = format!(
        "{name} {} {title} {description} {categories}",
        name.replace('-', " ")
    );
    let tokens: Vec<&str> = query
        .split(|c: char| c.is_whitespace() || c == '-' || c == '_')
        .filter(|t| !t.is_empty())
        .collect();
    if !tokens.is_empty() && tokens.iter().all(|tok| combined.contains(tok)) {
        return Some(5);
    }

    // Simple subsequence fuzzy match on item name (e.g. "btn" -> "button").
    if !query.contains(char::is_whitespace) && query.len() >= 2 && is_subsequence(&query, &name) {
        return Some(6);
    }

    None
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut hay_chars = haystack.chars();
    for ch in needle.chars() {
        if !hay_chars.any(|h| h == ch) {
            return false;
        }
    }
    true
}

fn format_paginated_items(
    entries: &[CatalogEntry],
    query: Option<&str>,
    registries: &[String],
    offset: usize,
    limit: usize,
) -> String {
    let total = entries.len();
    let effective_limit = if limit == 0 { total } else { limit };
    let page: Vec<&CatalogEntry> = entries
        .iter()
        .skip(offset)
        .take(effective_limit)
        .collect();
    let has_more = offset.saturating_add(page.len()) < total;

    let mut header = format!("Found {total} items");
    if let Some(q) = query {
        header.push_str(&format!(" matching \"{q}\""));
    }
    if !registries.is_empty() {
        header.push_str(&format!(" in registries {}", registries.join(", ")));
    }
    header.push(':');

    if page.is_empty() {
        return format!("{header}\n\nNo items in range (offset {offset}, total {total}).");
    }

    let start = offset + 1;
    let end = offset + page.len();
    let showing_range = format!("Showing items {start}-{end} of {total}:");

    let formatted_items: Vec<String> = page
        .iter()
        .map(|entry| {
            let mut parts = vec![
                format!("- {}", entry.item.name),
                format!("({})", entry.item.item_type.as_str()),
            ];
            if let Some(desc) = entry.item.description.as_deref().filter(|d| !d.is_empty()) {
                parts.push(format!("- {desc}"));
            }
            parts.push(format!("[{}]", entry.registry));
            parts.push(format!(
                "\n  Add command: `shadcn-dioxus add {}`",
                entry.add_command_argument
            ));
            parts.join(" ")
        })
        .collect();

    let mut out = format!(
        "{header}\n\n{showing_range}\n\n{}",
        formatted_items.join("\n\n")
    );

    if has_more {
        out.push_str(&format!(
            "\n\nMore items available. Use offset: {} to see the next page.",
            offset + effective_limit
        ));
    }

    out
}

fn format_skipped_registries(skipped: &[SkippedRegistry]) -> String {
    if skipped.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = skipped
        .iter()
        .map(|s| format!("- {}: {}", s.registry, s.message))
        .collect();
    let noun = if skipped.len() == 1 {
        "registry"
    } else {
        "registries"
    };
    format!(
        "\n\nSkipped {} {noun} that failed to load:\n{}",
        skipped.len(),
        lines.join("\n")
    )
}

fn format_registry_item(item: &RegistryItem) -> String {
    let mut parts = vec![format!("## {}", item.name)];
    if let Some(title) = item.title.as_deref().filter(|s| !s.is_empty()) {
        parts.push(format!("**Title:** {title}"));
    }
    if let Some(desc) = item.description.as_deref().filter(|s| !s.is_empty()) {
        parts.push(format!("\n{desc}\n"));
    }
    parts.push(format!("**Type:** {}", item.item_type.as_str()));

    if let Some(deps) = item.dependencies.as_deref().filter(|d| !d.is_empty()) {
        parts.push(format!("**Dependencies:** {}", deps.join(", ")));
    }
    if let Some(dev_deps) = item.dev_dependencies.as_deref().filter(|d| !d.is_empty()) {
        parts.push(format!("**Dev Dependencies:** {}", dev_deps.join(", ")));
    }
    if let Some(reg_deps) = item
        .registry_dependencies
        .as_deref()
        .filter(|d| !d.is_empty())
    {
        parts.push(format!("**Registry Dependencies:** {}", reg_deps.join(", ")));
    }
    if let Some(cats) = item.categories.as_deref().filter(|c| !c.is_empty()) {
        parts.push(format!("**Categories:** {}", cats.join(", ")));
    }
    if let Some(files) = item.files.as_deref().filter(|f| !f.is_empty()) {
        parts.push(format!("**Files:** {} file(s)", files.len()));
        for file in files {
            if let Some(content) = file.content.as_deref() {
                let lang = infer_code_fence_lang(&file.path);
                parts.push(format!(
                    "\n### File: {}\n```{lang}\n{content}\n```",
                    file.path
                ));
            } else {
                parts.push(format!("- {}", file.path));
            }
        }
    }
    if let Some(docs) = item.docs.as_deref().filter(|d| !d.is_empty()) {
        parts.push(format!("\n**Docs:**\n{docs}"));
    }

    parts.join("\n")
}

fn format_item_examples(items: &[RegistryItem], query: &str) -> String {
    let sections: Vec<String> = items
        .iter()
        .map(|item| {
            let mut parts = vec![format!("## Example: {}", item.name)];
            if let Some(desc) = item.description.as_deref().filter(|d| !d.is_empty()) {
                parts.push(format!("\n{desc}\n"));
            }
            if let Some(files) = item.files.as_deref() {
                for file in files {
                    if let Some(content) = file.content.as_deref() {
                        let lang = infer_code_fence_lang(&file.path);
                        parts.push(format!("### Code ({}):\n", file.path));
                        parts.push(format!("```{lang}"));
                        parts.push(content.to_string());
                        parts.push("```".to_string());
                    }
                }
            }
            parts.join("\n")
        })
        .collect();

    let plural = if items.len() == 1 { "" } else { "s" };
    format!(
        "# Usage Examples\n\nFound {} example{plural} matching \"{query}\":\n\n{}",
        items.len(),
        sections.join("\n\n---\n\n")
    )
}

fn infer_code_fence_lang(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".rs") {
        "rust"
    } else if lower.ends_with(".css") {
        "css"
    } else if lower.ends_with(".toml") {
        "toml"
    } else if lower.ends_with(".json") {
        "json"
    } else if lower.ends_with(".html") {
        "html"
    } else if lower.ends_with(".tsx") {
        "tsx"
    } else if lower.ends_with(".ts") {
        "typescript"
    } else if lower.ends_with(".js") || lower.ends_with(".mjs") || lower.ends_with(".cjs") {
        "javascript"
    } else if lower.ends_with(".md") {
        "markdown"
    } else {
        "text"
    }
}

fn extract_required_string(args: &Value, field: &str) -> Result<String, String> {
    args.get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("Invalid input parameters: `{field}` must be a string."))
}

fn extract_required_string_array(args: &Value, field: &str) -> Result<Vec<String>, String> {
    let Some(val) = args.get(field) else {
        return Err(format!(
            "Invalid input parameters: missing required array `{field}`."
        ));
    };
    parse_string_array(val, field)
}

fn extract_optional_string_array(args: &Value, field: &str) -> Result<Option<Vec<String>>, String> {
    match args.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(val) => parse_string_array(val, field).map(Some),
    }
}

fn parse_string_array(val: &Value, field: &str) -> Result<Vec<String>, String> {
    let Some(arr) = val.as_array() else {
        return Err(format!(
            "Invalid input parameters: `{field}` must be an array of strings."
        ));
    };
    let mut out = Vec::with_capacity(arr.len());
    for elem in arr {
        let Some(s) = elem.as_str() else {
            return Err(format!(
                "Invalid input parameters: every element of `{field}` must be a string."
            ));
        };
        out.push(s.to_string());
    }
    Ok(out)
}

fn extract_optional_usize(args: &Value, field: &str) -> Result<Option<usize>, String> {
    match args.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(val) => val
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| {
                format!("Invalid input parameters: `{field}` must be a non-negative integer.")
            }),
    }
}
