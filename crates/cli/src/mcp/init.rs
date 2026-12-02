use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use toml_edit::{Array, DocumentMut, Item, Table, value};

use crate::cli::McpClient;

pub const MCP_SERVER_KEY: &str = "shadcn-dioxus";
const OPENCODE_SCHEMA_URL: &str = "https://opencode.ai/config.json";

/// Result of writing an MCP client configuration file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpInitResult {
    pub client: McpClient,
    pub config_path: PathBuf,
}

/// Returns the target configuration file path for a given `McpClient` under `cwd`.
pub fn client_config_path(cwd: &Path, client: McpClient) -> PathBuf {
    match client {
        McpClient::Claude => cwd.join(".mcp.json"),
        McpClient::Cursor => cwd.join(".cursor").join("mcp.json"),
        McpClient::Vscode => cwd.join(".vscode").join("mcp.json"),
        McpClient::Opencode => cwd.join("opencode.json"),
        McpClient::Codex => cwd.join(".codex").join("config.toml"),
    }
}

/// Writes or idempotently updates the MCP client config for `client` under `cwd`,
/// preserving existing sibling servers, unrelated keys, and (for TOML) comments.
pub fn init_mcp_client(cwd: &Path, client: McpClient) -> Result<McpInitResult> {
    let config_path = client_config_path(cwd, client);
    if !shadcn_dioxus_schema::is_safe_target(
        &config_path.to_string_lossy(),
        &cwd.to_string_lossy(),
    ) {
        bail!(
            "refusing to write MCP config outside project root: `{}`",
            config_path.display()
        );
    }
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory {}", parent.display()))?;
    }

    match client {
        McpClient::Claude | McpClient::Cursor => {
            let patch = json!({
                "mcpServers": {
                    MCP_SERVER_KEY: {
                        "command": "shadcn-dioxus",
                        "args": ["mcp"],
                    }
                }
            });
            write_merged_json(&config_path, patch, false)?;
        }
        McpClient::Vscode => {
            let patch = json!({
                "servers": {
                    MCP_SERVER_KEY: {
                        "command": "shadcn-dioxus",
                        "args": ["mcp"],
                    }
                }
            });
            write_merged_json(&config_path, patch, false)?;
        }
        McpClient::Opencode => {
            let patch = json!({
                "mcp": {
                    MCP_SERVER_KEY: {
                        "type": "local",
                        "command": ["shadcn-dioxus", "mcp"],
                        "enabled": true,
                    }
                }
            });
            write_merged_json(&config_path, patch, true)?;
        }
        McpClient::Codex => {
            write_merged_codex_toml(&config_path)?;
        }
    }

    Ok(McpInitResult {
        client,
        config_path,
    })
}

fn write_merged_json(path: &Path, patch: Value, ensure_opencode_schema: bool) -> Result<()> {
    let mut base = if path.exists() {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        if raw.trim().is_empty() {
            json!({})
        } else {
            let parsed: Value = serde_json::from_str(&raw)
                .with_context(|| format!("failed to parse JSON in {}", path.display()))?;
            if !parsed.is_object() {
                bail!("expected top-level JSON object in {}", path.display());
            }
            parsed
        }
    } else {
        json!({})
    };

    if ensure_opencode_schema {
        if let Some(obj) = base.as_object_mut() {
            obj.entry("$schema".to_string())
                .or_insert_with(|| Value::String(OPENCODE_SCHEMA_URL.to_string()));
        }
    }

    deep_merge_json(&mut base, patch);

    let serialized = serde_json::to_string_pretty(&base)
        .with_context(|| format!("failed to serialize JSON for {}", path.display()))?;
    fs::write(path, format!("{serialized}\n"))
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

/// Recursively merges `patch` into `target`. Objects merge by key; arrays and scalars overwrite.
fn deep_merge_json(target: &mut Value, patch: Value) {
    match (target, patch) {
        (Value::Object(target_map), Value::Object(patch_map)) => {
            for (k, v) in patch_map {
                if let Some(existing) = target_map.get_mut(&k) {
                    deep_merge_json(existing, v);
                } else {
                    target_map.insert(k, v);
                }
            }
        }
        (slot, replacement) => {
            *slot = replacement;
        }
    }
}

fn write_merged_codex_toml(path: &Path) -> Result<()> {
    let mut doc = if path.exists() {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        raw.parse::<DocumentMut>()
            .with_context(|| format!("failed to parse TOML in {}", path.display()))?
    } else {
        DocumentMut::new()
    };

    if !doc.contains_key("mcp_servers") {
        let mut table = Table::new();
        table.set_implicit(true);
        doc["mcp_servers"] = Item::Table(table);
    }

    let Some(mcp_servers) = doc["mcp_servers"].as_table_mut() else {
        bail!(
            "expected `[mcp_servers]` to be a TOML table in {}",
            path.display()
        );
    };

    if !mcp_servers.contains_key(MCP_SERVER_KEY) {
        mcp_servers.insert(MCP_SERVER_KEY, Item::Table(Table::new()));
    }

    let Some(server_table) = mcp_servers[MCP_SERVER_KEY].as_table_mut() else {
        bail!(
            "expected `[mcp_servers.\"{MCP_SERVER_KEY}\"]` to be a TOML table in {}",
            path.display()
        );
    };

    server_table["command"] = value("shadcn-dioxus");
    let mut args = Array::new();
    args.push("mcp");
    server_table["args"] = value(args);

    let mut rendered = doc.to_string();
    if !rendered.ends_with('\n') {
        rendered.push('\n');
    }

    fs::write(path, rendered)
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}
