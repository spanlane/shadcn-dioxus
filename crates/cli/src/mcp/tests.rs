use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Cursor};

use serde_json::{Value, json};
use shadcn_dioxus_schema::{
    ComponentsJson, Registry, RegistryConfigItem, RegistryItem, RegistryItemFile, RegistryItemType,
};
use tempfile::TempDir;

use crate::cli::McpClient;
use crate::config::save_config;
use crate::mcp::init::{client_config_path, init_mcp_client};
use crate::mcp::protocol::{
    ERR_INVALID_PARAMS, ERR_INVALID_REQUEST, ERR_METHOD_NOT_FOUND, ERR_PARSE_ERROR, LogLevel,
};
use crate::mcp::server::McpServer;
use crate::mcp::tools::ToolContext;
use crate::mcp::transport::{Framing, MAX_CONTENT_LENGTH, Transport};

fn build_fixture_registry() -> TempDir {
    let dir = TempDir::new().unwrap();
    let styles_dir = dir.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    let mut button = RegistryItem::new("button", RegistryItemType::RegistryUi);
    button.title = Some("Button".to_string());
    button.description = Some("Interactive button component".to_string());
    button.categories = Some(vec!["forms".to_string(), "actions".to_string()]);
    button.dependencies = Some(vec!["monoxus@0.4.2".to_string()]);
    button.files = Some(vec![RegistryItemFile {
        path: "ui/button.rs".to_string(),
        content: Some("pub fn Button() -> Element { rsx! { button { \"Click\" } } }\n".to_string()),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    let mut card = RegistryItem::new("card", RegistryItemType::RegistryUi);
    card.title = Some("Card".to_string());
    card.description = Some("Container card layout".to_string());
    card.categories = Some(vec!["layout".to_string()]);
    card.files = Some(vec![RegistryItemFile {
        path: "ui/card.rs".to_string(),
        content: Some("pub fn Card() -> Element { rsx! { div { \"Card\" } } }\n".to_string()),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    let mut button_demo = RegistryItem::new("button-demo", RegistryItemType::RegistryExample);
    button_demo.title = Some("Button Demo".to_string());
    button_demo.description = Some("Basic button usage example".to_string());
    button_demo.files = Some(vec![RegistryItemFile {
        path: "examples/button_demo.rs".to_string(),
        content: Some("use crate::components::ui::button::Button;\nfn demo() {}\n".to_string()),
        item_type: RegistryItemType::RegistryExample,
        target: None,
    }]);

    for item in [&button, &card, &button_demo] {
        fs::write(
            styles_dir.join(format!("{}.json", item.name)),
            serde_json::to_string_pretty(item).unwrap(),
        )
        .unwrap();
    }

    let catalog = Registry {
        schema: None,
        name: "fixture".to_string(),
        homepage: "https://example.com".to_string(),
        include: None,
        items: vec![button, card, button_demo],
        pagination: None,
    };
    fs::write(
        styles_dir.join("registry.json"),
        serde_json::to_string_pretty(&catalog).unwrap(),
    )
    .unwrap();

    dir
}

fn run_ndjson_session(ctx: ToolContext, messages: &[Value]) -> Vec<Value> {
    let mut input = String::new();
    for msg in messages {
        input.push_str(&serde_json::to_string(msg).unwrap());
        input.push('\n');
    }

    let mut out = Vec::new();
    let mut server = McpServer::new(Cursor::new(input.into_bytes()), &mut out, ctx);
    server.run().unwrap();

    let raw = String::from_utf8(out).unwrap();
    raw.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<Value>(l).expect("every stdout line must be valid JSON"))
        .collect()
}

#[test]
fn transport_handles_ndjson_and_content_length_framing() {
    // 1. NDJSON framing
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n";
    let mut out = Vec::new();
    let mut transport = Transport::new(Cursor::new(input.as_bytes()), &mut out);
    let msg = transport.read_message().unwrap().unwrap();
    assert_eq!(transport.framing(), Framing::NewlineDelimited);
    assert!(msg.contains("\"ping\""));
    transport
        .write_message(&json!({"jsonrpc": "2.0", "id": 1, "result": {}}))
        .unwrap();
    assert!(transport.read_message().unwrap().is_none());
    let rendered = String::from_utf8(out).unwrap();
    assert!(rendered.ends_with('\n'));
    assert!(!rendered.starts_with("Content-Length:"));

    // 2. Content-Length framing (case-insensitive header + extra header)
    let body = "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}";
    let framed = format!(
        "content-length: {}\r\nContent-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n{}",
        body.len(),
        body
    );
    let mut out2 = Vec::new();
    let mut transport2 = Transport::new(Cursor::new(framed.as_bytes()), &mut out2);
    let msg2 = transport2.read_message().unwrap().unwrap();
    assert_eq!(transport2.framing(), Framing::ContentLength);
    assert_eq!(msg2, body);
    transport2
        .write_message(&json!({"jsonrpc": "2.0", "id": 2, "result": {}}))
        .unwrap();
    assert!(transport2.read_message().unwrap().is_none());
    let rendered2 = String::from_utf8(out2).unwrap();
    assert!(rendered2.starts_with("Content-Length: "));
    let (_, reply_body) = rendered2.split_once("\r\n\r\n").unwrap();
    let parsed: Value = serde_json::from_str(reply_body).unwrap();
    assert_eq!(parsed["id"], 2);
}

#[test]
fn transport_rejects_oversized_content_length_and_supports_content_type_first() {
    // 1. Oversized Content-Length (> MAX_CONTENT_LENGTH) rejected with InvalidData (no OOM)
    let oversized = format!(
        "Content-Length: {}\r\n\r\n{{}}",
        MAX_CONTENT_LENGTH + 1
    );
    let mut out = Vec::new();
    let mut transport = Transport::new(Cursor::new(oversized.as_bytes()), &mut out);
    let err = transport
        .read_message()
        .expect_err("oversized Content-Length must fail");
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);

    // 2. Huge value beyond usize/cap rejected with InvalidData
    let huge = "Content-Length: 999999999999999999\r\n\r\n{}";
    let mut out_huge = Vec::new();
    let mut transport_huge = Transport::new(Cursor::new(huge.as_bytes()), &mut out_huge);
    let err_huge = transport_huge
        .read_message()
        .expect_err("huge Content-Length must fail");
    assert_eq!(err_huge.kind(), io::ErrorKind::InvalidData);

    // 3. Content-Type header before Content-Length header
    let body = "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"ping\"}";
    let ct_first = format!(
        "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    let mut out_ct = Vec::new();
    let mut transport_ct = Transport::new(Cursor::new(ct_first.as_bytes()), &mut out_ct);
    let msg = transport_ct.read_message().unwrap().unwrap();
    assert_eq!(transport_ct.framing(), Framing::ContentLength);
    assert_eq!(msg, body);
    assert!(transport_ct.read_message().unwrap().is_none());

    // 4. Content-Type header block missing Content-Length fails with InvalidData
    let missing_len = "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n{}";
    let mut out_missing = Vec::new();
    let mut transport_missing = Transport::new(Cursor::new(missing_len.as_bytes()), &mut out_missing);
    let err_missing = transport_missing
        .read_message()
        .expect_err("header block missing Content-Length must fail");
    assert_eq!(err_missing.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn lifecycle_error_codes_and_logging_level_filtering() {
    let dir = TempDir::new().unwrap();
    let ctx = ToolContext {
        cwd: dir.path().to_path_buf(),
        registry_override: None,
        proxy: None,
        env_overrides: None,
    };

    // Include malformed JSON, invalid request, unknown method, invalid setLevel, valid lifecycle
    let raw_input = [
        "{not valid json",
        r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/unknown_ignored"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"no/such_method"}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"logging/setLevel","params":{"level":"bogus"}}"#,
        r#"{"jsonrpc":"2.0","id":6,"method":"logging/setLevel","params":{"level":"error"}}"#,
        r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{}}"#,
    ]
    .join("\n")
        + "\n";

    let mut out = Vec::new();
    let mut server = McpServer::new(Cursor::new(raw_input.into_bytes()), &mut out, ctx);
    server.run().unwrap();
    assert!(server.is_initialized());
    assert_eq!(server.min_log_level(), LogLevel::Error);

    // send_log below Error is filtered; at Error is emitted
    server
        .send_log(LogLevel::Warning, "test", json!("filtered"))
        .unwrap();
    server
        .send_log(LogLevel::Error, "test", json!("emitted"))
        .unwrap();

    let raw = String::from_utf8(out).unwrap();
    let frames: Vec<Value> = raw
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();

    // Expect: parse error, invalid request, initialize, ping, method not found, invalid setLevel, valid setLevel, missing tool name, 1 emitted log = 9 frames (0 replies for notifications)
    assert_eq!(frames.len(), 9, "frames: {frames:#?}");
    assert_eq!(frames[0]["error"]["code"], ERR_PARSE_ERROR);
    assert_eq!(frames[1]["error"]["code"], ERR_INVALID_REQUEST);
    assert_eq!(frames[2]["id"], 2);
    assert_eq!(frames[2]["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(frames[2]["result"]["serverInfo"]["name"], "shadcn-dioxus");
    assert!(frames[2]["result"]["capabilities"].get("resources").is_none());
    assert_eq!(frames[3]["id"], 3);
    assert_eq!(frames[3]["result"], json!({}));
    assert_eq!(frames[4]["id"], 4);
    assert_eq!(frames[4]["error"]["code"], ERR_METHOD_NOT_FOUND);
    assert_eq!(frames[5]["id"], 5);
    assert_eq!(frames[5]["error"]["code"], ERR_INVALID_PARAMS);
    assert_eq!(frames[6]["id"], 6);
    assert_eq!(frames[6]["result"], json!({}));
    assert_eq!(frames[7]["id"], 7);
    assert_eq!(frames[7]["error"]["code"], ERR_INVALID_PARAMS);
    assert_eq!(frames[8]["method"], "notifications/message");
    assert_eq!(frames[8]["params"]["level"], "error");
    assert_eq!(frames[8]["params"]["data"], "emitted");
}

#[test]
fn all_seven_tools_and_missing_env_logging_notification() {
    let fixture = build_fixture_registry();
    let project = TempDir::new().unwrap();

    let mut cfg = ComponentsJson::default();
    cfg.registries.insert(
        "@private".to_string(),
        RegistryConfigItem::Advanced {
            url: "https://private.example.test/r/{name}.json".to_string(),
            params: None,
            headers: Some(BTreeMap::from([(
                "Authorization".to_string(),
                "Bearer ${MISSING_UNIT_TOKEN}".to_string(),
            )])),
        },
    );
    save_config(project.path(), &cfg).unwrap();

    let ctx = ToolContext {
        cwd: project.path().to_path_buf(),
        registry_override: Some(fixture.path().to_string_lossy().into_owned()),
        proxy: None,
        env_overrides: Some(BTreeMap::from([(
            "MISSING_UNIT_TOKEN".to_string(),
            String::new(),
        )])),
    };

    let frames = run_ndjson_session(
        ctx,
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_project_registries"}}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_items_in_registries","arguments":{"registries":["@shadcn","@private"]}}}),
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"search_items_in_registries","arguments":{"registries":["@shadcn"],"query":"forms"}}}),
            json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"view_items_in_registries","arguments":{"items":["@shadcn/button"]}}}),
            json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"get_item_examples_from_registries","arguments":{"registries":["@shadcn"],"query":"button-demo"}}}),
            json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"get_add_command_for_items","arguments":{"items":["@shadcn/button","@shadcn/card"]}}}),
            json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"get_add_command_for_items","arguments":{"items":[]}}}),
            json!({"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"get_audit_checklist"}}),
        ],
    );

    // tools/list returns all 7 tools
    let tools_list = frames
        .iter()
        .find(|f| f.get("id") == Some(&json!(1)))
        .unwrap();
    let tools = tools_list["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 7);

    // 1. get_project_registries lists @shadcn and @private
    let r2 = frames.iter().find(|f| f.get("id") == Some(&json!(2))).unwrap();
    let t2 = r2["result"]["content"][0]["text"].as_str().unwrap();
    assert!(t2.contains("@shadcn"), "t2: {t2}");
    assert!(t2.contains("@private"), "t2: {t2}");
    assert!(t2.contains("shadcn-dioxus search @shadcn"), "t2: {t2}");
    assert!(t2.contains("shadcn-dioxus view @shadcn/button"), "t2: {t2}");
    assert!(!t2.contains("shadcn-dioxus view @shadcn`"), "t2: {t2}");

    // 2. notifications/message emitted for MISSING_UNIT_TOKEN prior to id=3 response
    let notif_idx = frames
        .iter()
        .position(|f| {
            f.get("method") == Some(&json!("notifications/message"))
                && f.to_string().contains("MISSING_UNIT_TOKEN")
        })
        .expect("expected notifications/message for MISSING_UNIT_TOKEN");
    let r3_idx = frames
        .iter()
        .position(|f| f.get("id") == Some(&json!(3)))
        .unwrap();
    assert!(notif_idx < r3_idx);
    let t3 = frames[r3_idx]["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(t3.contains("button"), "t3: {t3}");
    assert!(t3.contains("card"), "t3: {t3}");
    assert!(!t3.contains("button-demo"), "examples excluded from default list: {t3}");
    assert!(t3.contains("Skipped 1 registry"), "t3: {t3}");

    // 3. search_items_in_registries matches category "forms" -> button
    let r4 = frames.iter().find(|f| f.get("id") == Some(&json!(4))).unwrap();
    let t4 = r4["result"]["content"][0]["text"].as_str().unwrap();
    assert!(t4.contains("button"), "t4: {t4}");
    assert!(!t4.contains("- card"), "t4: {t4}");

    // 4. view_items_in_registries includes metadata + source file content
    let r5 = frames.iter().find(|f| f.get("id") == Some(&json!(5))).unwrap();
    let t5 = r5["result"]["content"][0]["text"].as_str().unwrap();
    assert!(t5.contains("## button"), "t5: {t5}");
    assert!(t5.contains("pub fn Button()"), "t5: {t5}");

    // 5. get_item_examples_from_registries finds registry:example with rust fence
    let r6 = frames.iter().find(|f| f.get("id") == Some(&json!(6))).unwrap();
    let t6 = r6["result"]["content"][0]["text"].as_str().unwrap();
    assert!(t6.contains("# Usage Examples"), "t6: {t6}");
    assert!(t6.contains("## Example: button-demo"), "t6: {t6}");
    assert!(t6.contains("```rust"), "t6: {t6}");

    // 6. get_add_command_for_items
    let r7 = frames.iter().find(|f| f.get("id") == Some(&json!(7))).unwrap();
    assert_eq!(
        r7["result"]["content"][0]["text"],
        "shadcn-dioxus add @shadcn/button @shadcn/card"
    );
    let r8 = frames.iter().find(|f| f.get("id") == Some(&json!(8))).unwrap();
    assert_eq!(r8["result"]["isError"], true);

    // 7. get_audit_checklist
    let r9 = frames.iter().find(|f| f.get("id") == Some(&json!(9))).unwrap();
    let t9 = r9["result"]["content"][0]["text"].as_str().unwrap();
    assert!(t9.contains("Cargo.toml"), "t9: {t9}");
    assert!(t9.contains("cargo check"), "t9: {t9}");
}

#[test]
fn init_mcp_client_preserves_siblings_and_is_idempotent() {
    let dir = TempDir::new().unwrap();

    // Seed sibling servers for all 5 clients
    fs::write(
        dir.path().join(".mcp.json"),
        "{\"mcpServers\":{\"other\":{\"command\":\"other-bin\"}}}\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join(".cursor")).unwrap();
    fs::write(
        dir.path().join(".cursor/mcp.json"),
        "{\"mcpServers\":{\"other\":{\"command\":\"other-bin\"}}}\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join(".vscode")).unwrap();
    fs::write(
        dir.path().join(".vscode/mcp.json"),
        "{\"servers\":{\"other\":{\"command\":\"other-bin\"}}}\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("opencode.json"),
        "{\"mcp\":{\"other\":{\"type\":\"local\",\"command\":[\"other\"]}}}\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join(".codex")).unwrap();
    fs::write(
        dir.path().join(".codex/config.toml"),
        "# Keep this user comment\n[mcp_servers.other]\ncommand = \"other-bin\"\n",
    )
    .unwrap();

    for client in [
        McpClient::Claude,
        McpClient::Cursor,
        McpClient::Vscode,
        McpClient::Opencode,
        McpClient::Codex,
    ] {
        let first = init_mcp_client(dir.path(), client).unwrap();
        assert_eq!(first.config_path, client_config_path(dir.path(), client));
        let content_first = fs::read_to_string(&first.config_path).unwrap();

        let second = init_mcp_client(dir.path(), client).unwrap();
        let content_second = fs::read_to_string(&second.config_path).unwrap();
        assert_eq!(
            content_first, content_second,
            "mcp init must be byte-identical on second run for {client:?}"
        );
    }

    // Verify sibling preservation + expected schemas
    let claude: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join(".mcp.json")).unwrap()).unwrap();
    assert_eq!(claude["mcpServers"]["other"]["command"], "other-bin");
    assert_eq!(
        claude["mcpServers"]["shadcn-dioxus"]["command"],
        "shadcn-dioxus"
    );
    assert_eq!(
        claude["mcpServers"]["shadcn-dioxus"]["args"],
        json!(["mcp"])
    );

    let vscode: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join(".vscode/mcp.json")).unwrap())
            .unwrap();
    assert_eq!(vscode["servers"]["other"]["command"], "other-bin");
    assert_eq!(vscode["servers"]["shadcn-dioxus"]["command"], "shadcn-dioxus");

    let opencode: Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("opencode.json")).unwrap())
            .unwrap();
    assert_eq!(opencode["$schema"], "https://opencode.ai/config.json");
    assert_eq!(opencode["mcp"]["other"]["type"], "local");
    assert_eq!(opencode["mcp"]["shadcn-dioxus"]["type"], "local");
    assert_eq!(
        opencode["mcp"]["shadcn-dioxus"]["command"],
        json!(["shadcn-dioxus", "mcp"])
    );
    assert_eq!(opencode["mcp"]["shadcn-dioxus"]["enabled"], true);

    let codex_raw = fs::read_to_string(dir.path().join(".codex/config.toml")).unwrap();
    assert!(codex_raw.contains("# Keep this user comment"));
    assert!(codex_raw.contains("[mcp_servers.other]"));
    assert!(codex_raw.contains("shadcn-dioxus"));
    let codex_doc: toml_edit::DocumentMut = codex_raw.parse().unwrap();
    assert_eq!(
        codex_doc["mcp_servers"]["shadcn-dioxus"]["command"].as_str(),
        Some("shadcn-dioxus")
    );
}
