use serde_json::{Map, Value, json};

pub const JSONRPC_VERSION: &str = "2.0";
pub const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &["2025-03-26", "2024-11-05"];
pub const DEFAULT_PROTOCOL_VERSION: &str = "2024-11-05";

pub const ERR_PARSE_ERROR: i64 = -32700;
pub const ERR_INVALID_REQUEST: i64 = -32600;
pub const ERR_METHOD_NOT_FOUND: i64 = -32601;
pub const ERR_INVALID_PARAMS: i64 = -32602;
pub const ERR_INTERNAL_ERROR: i64 = -32603;

/// RFC-5424 MCP logging severity levels ordered from lowest (`Debug`) to highest (`Emergency`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    Debug = 0,
    #[default]
    Info = 1,
    Notice = 2,
    Warning = 3,
    Error = 4,
    Critical = 5,
    Alert = 6,
    Emergency = 7,
}

impl LogLevel {
    /// Parses a lowercase MCP log level name.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "debug" => Some(Self::Debug),
            "info" => Some(Self::Info),
            "notice" => Some(Self::Notice),
            "warning" => Some(Self::Warning),
            "error" => Some(Self::Error),
            "critical" => Some(Self::Critical),
            "alert" => Some(Self::Alert),
            "emergency" => Some(Self::Emergency),
            _ => None,
        }
    }

    /// Returns the canonical lowercase MCP log level name.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Notice => "notice",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Critical => "critical",
            Self::Alert => "alert",
            Self::Emergency => "emergency",
        }
    }
}

/// A validated incoming JSON-RPC 2.0 request or notification.
#[derive(Debug, Clone)]
pub struct JsonRpcRequest {
    pub id: Option<Value>,
    pub method: String,
    pub params: Option<Value>,
}

/// Negotiates the MCP protocol version against the server's supported versions.
pub fn negotiate_protocol_version(requested: Option<&str>) -> &'static str {
    match requested {
        Some(ver) => SUPPORTED_PROTOCOL_VERSIONS
            .iter()
            .copied()
            .find(|&supported| supported == ver)
            .unwrap_or(DEFAULT_PROTOCOL_VERSION),
        None => DEFAULT_PROTOCOL_VERSION,
    }
}

/// Parses and validates a raw JSON-RPC 2.0 message string.
/// Returns a ready-to-send JSON-RPC error response on parse or structural errors.
pub fn parse_request(raw: &str) -> Result<JsonRpcRequest, Value> {
    let value: Value = serde_json::from_str(raw).map_err(|err| {
        error_response(
            Value::Null,
            ERR_PARSE_ERROR,
            format!("Parse error: {err}"),
            None,
        )
    })?;

    let Some(obj) = value.as_object() else {
        return Err(error_response(
            Value::Null,
            ERR_INVALID_REQUEST,
            "Invalid Request: expected JSON object",
            None,
        ));
    };

    let id = obj.get("id").cloned();

    let is_v2 = obj
        .get("jsonrpc")
        .and_then(Value::as_str)
        .is_some_and(|v| v == JSONRPC_VERSION);
    if !is_v2 {
        return Err(error_response(
            id.unwrap_or(Value::Null),
            ERR_INVALID_REQUEST,
            "Invalid Request: `jsonrpc` must be \"2.0\"",
            None,
        ));
    }

    let Some(method) = obj
        .get("method")
        .and_then(Value::as_str)
        .filter(|m| !m.is_empty())
    else {
        return Err(error_response(
            id.unwrap_or(Value::Null),
            ERR_INVALID_REQUEST,
            "Invalid Request: `method` must be a non-empty string",
            None,
        ));
    };

    let params = obj.get("params").cloned();

    Ok(JsonRpcRequest {
        id,
        method: method.to_string(),
        params,
    })
}

/// Builds a JSON-RPC 2.0 success response.
pub fn success_response(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": JSONRPC_VERSION,
        "id": id,
        "result": result,
    })
}

/// Builds a JSON-RPC 2.0 error response.
pub fn error_response(
    id: Value,
    code: i64,
    message: impl Into<String>,
    data: Option<Value>,
) -> Value {
    let mut err_obj = Map::new();
    err_obj.insert("code".to_string(), json!(code));
    err_obj.insert("message".to_string(), json!(message.into()));
    if let Some(d) = data {
        err_obj.insert("data".to_string(), d);
    }

    json!({
        "jsonrpc": JSONRPC_VERSION,
        "id": id,
        "error": Value::Object(err_obj),
    })
}

/// Builds an MCP `notifications/message` logging notification.
pub fn log_notification(level: LogLevel, logger: &str, data: Value) -> Value {
    json!({
        "jsonrpc": JSONRPC_VERSION,
        "method": "notifications/message",
        "params": {
            "level": level.as_str(),
            "logger": logger,
            "data": data,
        },
    })
}

/// Builds an MCP `tools/call` text result payload.
pub fn tool_text_result(text: impl Into<String>, is_error: bool) -> Value {
    if is_error {
        json!({
            "content": [
                {
                    "type": "text",
                    "text": text.into(),
                }
            ],
            "isError": true,
        })
    } else {
        json!({
            "content": [
                {
                    "type": "text",
                    "text": text.into(),
                }
            ],
        })
    }
}
