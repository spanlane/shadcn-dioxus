#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use shadcn_dioxus_schema::{
    ComponentsJson, Registry, RegistryConfigItem, RegistryItem, RegistryItemFile, RegistryItemType,
};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_shadcn-dioxus");

fn build_offline_mcp_fixture() -> TempDir {
    let dir = TempDir::new().unwrap();
    let styles_dir = dir.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    let mut button = RegistryItem::new("button", RegistryItemType::RegistryUi);
    button.title = Some("Button".to_string());
    button.description = Some("Interactive button component".to_string());
    button.categories = Some(vec!["forms".to_string()]);
    button.dependencies = Some(vec!["monoxus@0.4.2".to_string()]);
    button.files = Some(vec![RegistryItemFile {
        path: "ui/button.rs".to_string(),
        content: Some(
            "pub fn Button() -> Element { rsx! { button { \"Click me\" } } }\n".to_string(),
        ),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    let mut card = RegistryItem::new("card", RegistryItemType::RegistryUi);
    card.title = Some("Card".to_string());
    card.description = Some("Card surface container".to_string());
    card.categories = Some(vec!["layout".to_string()]);
    card.files = Some(vec![RegistryItemFile {
        path: "ui/card.rs".to_string(),
        content: Some("pub fn Card() -> Element { rsx! { div { \"Card\" } } }\n".to_string()),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    let mut button_demo = RegistryItem::new("button-demo", RegistryItemType::RegistryExample);
    button_demo.title = Some("Button Demo".to_string());
    button_demo.description = Some("Demonstrates primary button usage".to_string());
    button_demo.files = Some(vec![RegistryItemFile {
        path: "examples/button_demo.rs".to_string(),
        content: Some("use crate::components::ui::button::Button;\n\npub fn ButtonDemo() {}\n".to_string()),
        item_type: RegistryItemType::RegistryExample,
        target: None,
    }]);

    for item in [&button, &card, &button_demo] {
        let json_str = serde_json::to_string_pretty(item).unwrap();
        fs::write(styles_dir.join(format!("{}.json", item.name)), &json_str).unwrap();
        fs::write(dir.path().join(format!("{}.json", item.name)), &json_str).unwrap();
    }

    let catalog = Registry {
        schema: None,
        name: "e2e-fixture".to_string(),
        homepage: "https://example.com".to_string(),
        include: None,
        items: vec![button, card, button_demo],
        pagination: None,
    };
    let catalog_json = serde_json::to_string_pretty(&catalog).unwrap();
    fs::write(styles_dir.join("registry.json"), &catalog_json).unwrap();
    fs::write(dir.path().join("registry.json"), &catalog_json).unwrap();

    dir
}

fn write_components_json(project_dir: &Path, local_fixture: &Path) {
    let mut cfg = ComponentsJson::default();
    cfg.registries.insert(
        "@local".to_string(),
        RegistryConfigItem::Simple(format!("file://{}/{{name}}.json", local_fixture.display())),
    );
    cfg.registries.insert(
        "@private".to_string(),
        RegistryConfigItem::Advanced {
            url: "https://private.example.test/r/{name}.json".to_string(),
            params: None,
            headers: Some(BTreeMap::from([(
                "Authorization".to_string(),
                "Bearer ${MISSING_MCP_TOKEN}".to_string(),
            )])),
        },
    );
    let rendered = serde_json::to_string_pretty(&cfg).unwrap();
    fs::write(project_dir.join("components.json"), format!("{rendered}\n")).unwrap();
}

#[test]
fn mcp_stdio_server_e2e_stdout_purity_all_seven_tools_and_logging() {
    let fixture = build_offline_mcp_fixture();
    let project = TempDir::new().unwrap();
    write_components_json(project.path(), fixture.path());

    let mut child = Command::new(BIN)
        .args([
            "mcp",
            "--cwd",
            &project.path().to_string_lossy(),
            "--registry",
            &fixture.path().to_string_lossy(),
        ])
        .env_remove("MISSING_MCP_TOKEN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn shadcn-dioxus mcp");

    let requests = [
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "e2e-client", "version": "0.1.0" }
            }
        }),
        json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "ping"
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/list"
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "get_project_registries",
                "arguments": {}
            }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "list_items_in_registries",
                "arguments": {
                    "registries": ["@shadcn", "@private"]
                }
            }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "search_items_in_registries",
                "arguments": {
                    "registries": ["@shadcn"],
                    "query": "card"
                }
            }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "view_items_in_registries",
                "arguments": {
                    "items": ["@local/button"]
                }
            }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 8,
            "method": "tools/call",
            "params": {
                "name": "get_item_examples_from_registries",
                "arguments": {
                    "registries": ["@shadcn"],
                    "query": "button-demo"
                }
            }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "tools/call",
            "params": {
                "name": "get_add_command_for_items",
                "arguments": {
                    "items": ["@shadcn/button", "@local/card"]
                }
            }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": {
                "name": "get_audit_checklist"
            }
        }),
    ];

    {
        let mut stdin = child.stdin.take().expect("piped stdin");
        for req in &requests {
            writeln!(stdin, "{}", serde_json::to_string(req).unwrap()).unwrap();
        }
        stdin.flush().unwrap();
        // Dropping stdin sends EOF so the server exits cleanly.
    }

    let output = child.wait_with_output().expect("failed waiting for mcp server");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "mcp server exited with {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status
    );
    assert!(
        stderr.is_empty(),
        "expected empty stderr in normal MCP session, got:\n{stderr}"
    );

    // Strict stdout purity gate: EVERY non-empty stdout line must be valid JSON-RPC 2.0.
    let mut frames: Vec<Value> = Vec::new();
    for (line_no, line) in stdout.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).unwrap_or_else(|err| {
            panic!("stdout line {} is not valid JSON ({err}): {line}", line_no + 1)
        });
        assert_eq!(
            parsed.get("jsonrpc"),
            Some(&json!("2.0")),
            "stdout line {} missing jsonrpc 2.0: {parsed}",
            line_no + 1
        );
        frames.push(parsed);
    }

    // Verify initialize, ping, tools/list
    let find_by_id = |id: i64| -> &Value {
        frames
            .iter()
            .find(|f| f.get("id") == Some(&json!(id)))
            .unwrap_or_else(|| panic!("missing response for id={id}"))
    };

    let init_resp = find_by_id(1);
    assert_eq!(init_resp["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(init_resp["result"]["serverInfo"]["name"], "shadcn-dioxus");
    assert!(init_resp["result"]["capabilities"]["logging"].is_object());
    assert!(init_resp["result"]["capabilities"]["tools"].is_object());
    assert!(init_resp["result"]["capabilities"].get("resources").is_none());

    assert_eq!(find_by_id(2)["result"], json!({}));

    let tools = find_by_id(3)["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 7);
    let tool_names: Vec<&str> = tools
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for expected in [
        "get_project_registries",
        "list_items_in_registries",
        "search_items_in_registries",
        "view_items_in_registries",
        "get_item_examples_from_registries",
        "get_add_command_for_items",
        "get_audit_checklist",
    ] {
        assert!(
            tool_names.contains(&expected),
            "missing tool `{expected}` in {tool_names:?}"
        );
    }

    // Tool 1: get_project_registries
    let t4 = find_by_id(4)["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(t4.contains("@shadcn"));
    assert!(t4.contains("@local"));
    assert!(t4.contains("@private"));
    assert!(t4.contains("shadcn-dioxus search @shadcn"), "t4: {t4}");
    assert!(t4.contains("shadcn-dioxus view @shadcn/button"), "t4: {t4}");
    assert!(!t4.contains("shadcn-dioxus view @shadcn`"), "t4: {t4}");

    // Logging notification gate: notifications/message for MISSING_MCP_TOKEN emitted prior to id=5 response
    let notif_pos = frames
        .iter()
        .position(|f| {
            f.get("method") == Some(&json!("notifications/message"))
                && matches!(
                    f["params"]["level"].as_str(),
                    Some("warning") | Some("error")
                )
                && f["params"]["data"]
                    .to_string()
                    .contains("MISSING_MCP_TOKEN")
        })
        .expect("expected notifications/message for MISSING_MCP_TOKEN");
    let id5_pos = frames
        .iter()
        .position(|f| f.get("id") == Some(&json!(5)))
        .unwrap();
    assert!(
        notif_pos < id5_pos,
        "logging notification must precede id=5 response"
    );

    // Tool 2: list_items_in_registries
    let t5 = find_by_id(5)["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(t5.contains("button"));
    assert!(t5.contains("card"));
    assert!(t5.contains("Skipped 1 registry"));

    // Tool 3: search_items_in_registries
    let t6 = find_by_id(6)["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(t6.contains("card"));

    // Tool 4: view_items_in_registries
    let t7 = find_by_id(7)["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(t7.contains("## button"));
    assert!(t7.contains("Click me"));

    // Tool 5: get_item_examples_from_registries
    let t8 = find_by_id(8)["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(t8.contains("# Usage Examples"));
    assert!(t8.contains("## Example: button-demo"));
    assert!(t8.contains("```rust"));
    assert!(t8.contains("pub fn ButtonDemo()"));

    // Tool 6: get_add_command_for_items
    assert_eq!(
        find_by_id(9)["result"]["content"][0]["text"],
        "shadcn-dioxus add @shadcn/button @local/card"
    );

    // Tool 7: get_audit_checklist
    let t10 = find_by_id(10)["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(t10.contains("## Component Audit Checklist"));
    assert!(t10.contains("cargo check"));
}

#[test]
fn mcp_init_e2e_all_five_clients_preserve_siblings_and_are_idempotent() {
    let dir = TempDir::new().unwrap();

    // Pre-seed sibling servers for all 5 clients
    fs::write(
        dir.path().join(".mcp.json"),
        "{\"mcpServers\":{\"sibling\":{\"command\":\"sib\"}}}\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join(".cursor")).unwrap();
    fs::write(
        dir.path().join(".cursor/mcp.json"),
        "{\"mcpServers\":{\"sibling\":{\"command\":\"sib\"}}}\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join(".vscode")).unwrap();
    fs::write(
        dir.path().join(".vscode/mcp.json"),
        "{\"servers\":{\"sibling\":{\"command\":\"sib\"}}}\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("opencode.json"),
        "{\"mcp\":{\"sibling\":{\"type\":\"local\",\"command\":[\"sib\"]}}}\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join(".codex")).unwrap();
    fs::write(
        dir.path().join(".codex/config.toml"),
        "# sibling comment\n[mcp_servers.sibling]\ncommand = \"sib\"\n",
    )
    .unwrap();

    let cases = [
        ("claude", ".mcp.json"),
        ("cursor", ".cursor/mcp.json"),
        ("vscode", ".vscode/mcp.json"),
        ("opencode", "opencode.json"),
        ("codex", ".codex/config.toml"),
    ];

    for (client, rel_path) in cases {
        let out1 = Command::new(BIN)
            .args([
                "mcp",
                "init",
                "--client",
                client,
                "--cwd",
                &dir.path().to_string_lossy(),
                "--silent",
            ])
            .output()
            .expect("failed to run mcp init");
        assert!(
            out1.status.success(),
            "mcp init --client {client} failed: {}",
            String::from_utf8_lossy(&out1.stderr)
        );
        assert!(
            out1.stdout.is_empty(),
            "expected empty stdout with --silent for {client}"
        );

        let target = dir.path().join(rel_path);
        let first_bytes = fs::read_to_string(&target).unwrap();

        let out2 = Command::new(BIN)
            .args([
                "mcp",
                "init",
                "--client",
                client,
                "--cwd",
                &dir.path().to_string_lossy(),
            ])
            .output()
            .expect("failed to run second mcp init");
        assert!(
            out2.status.success(),
            "second mcp init --client {client} failed: {}",
            String::from_utf8_lossy(&out2.stderr)
        );

        let second_bytes = fs::read_to_string(&target).unwrap();
        assert_eq!(
            first_bytes, second_bytes,
            "mcp init --client {client} must be byte-identical on second run"
        );
    }

    let claude: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join(".mcp.json")).unwrap()).unwrap();
    assert_eq!(claude["mcpServers"]["sibling"]["command"], "sib");
    assert_eq!(
        claude["mcpServers"]["shadcn-dioxus"]["command"],
        "shadcn-dioxus"
    );

    let cursor: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join(".cursor/mcp.json")).unwrap())
            .unwrap();
    assert_eq!(cursor["mcpServers"]["sibling"]["command"], "sib");
    assert_eq!(
        cursor["mcpServers"]["shadcn-dioxus"]["args"],
        json!(["mcp"])
    );

    let vscode: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join(".vscode/mcp.json")).unwrap())
            .unwrap();
    assert_eq!(vscode["servers"]["sibling"]["command"], "sib");
    assert_eq!(vscode["servers"]["shadcn-dioxus"]["command"], "shadcn-dioxus");

    let opencode: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("opencode.json")).unwrap())
            .unwrap();
    assert_eq!(opencode["$schema"], "https://opencode.ai/config.json");
    assert_eq!(opencode["mcp"]["sibling"]["type"], "local");
    assert_eq!(opencode["mcp"]["shadcn-dioxus"]["enabled"], true);

    let codex_raw = fs::read_to_string(dir.path().join(".codex/config.toml")).unwrap();
    assert!(codex_raw.contains("# sibling comment"));
    assert!(codex_raw.contains("[mcp_servers.sibling]"));
    assert!(codex_raw.contains("shadcn-dioxus"));
}
