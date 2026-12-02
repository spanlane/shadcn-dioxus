use std::io::{self, BufRead, Write};

use serde_json::{Value, json};

use crate::mcp::protocol::{
    ERR_INVALID_PARAMS, ERR_METHOD_NOT_FOUND, JsonRpcRequest, LogLevel, error_response,
    log_notification, negotiate_protocol_version, parse_request, success_response,
};
use crate::mcp::tools::{ToolContext, call_tool, list_tools};
use crate::mcp::transport::Transport;

/// JSON-RPC 2.0 MCP stdio server.
///
/// Enforces strict stdout purity: all outgoing bytes pass exclusively through `Transport::write_message`.
pub struct McpServer<R: BufRead, W: Write> {
    transport: Transport<R, W>,
    ctx: ToolContext,
    initialized: bool,
    min_log_level: LogLevel,
}

impl<R: BufRead, W: Write> McpServer<R, W> {
    /// Creates a new `McpServer` over the given buffered reader and writer.
    pub fn new(reader: R, writer: W, ctx: ToolContext) -> Self {
        Self {
            transport: Transport::new(reader, writer),
            ctx,
            initialized: false,
            min_log_level: LogLevel::Info,
        }
    }

    /// Returns whether the client has sent `notifications/initialized` (or `initialized`).
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Returns the currently active minimum MCP logging severity level.
    pub fn min_log_level(&self) -> LogLevel {
        self.min_log_level
    }

    /// Emits an MCP `notifications/message` frame if `level >= self.min_log_level`.
    pub fn send_log(&mut self, level: LogLevel, logger: &str, data: Value) -> io::Result<()> {
        if level >= self.min_log_level {
            let msg = log_notification(level, logger, data);
            self.transport.write_message(&msg)?;
        }
        Ok(())
    }

    /// Runs the JSON-RPC 2.0 request/notification loop until clean EOF on the input stream.
    pub fn run(&mut self) -> io::Result<()> {
        while let Some(raw) = self.transport.read_message()? {
            match parse_request(&raw) {
                Ok(req) => self.handle_request(req)?,
                Err(err_resp) => self.transport.write_message(&err_resp)?,
            }
        }
        Ok(())
    }

    fn handle_request(&mut self, req: JsonRpcRequest) -> io::Result<()> {
        match req.method.as_str() {
            "initialize" => {
                let requested = req
                    .params
                    .as_ref()
                    .and_then(|p| p.get("protocolVersion"))
                    .and_then(Value::as_str);
                let protocol_version = negotiate_protocol_version(requested);
                let result = json!({
                    "protocolVersion": protocol_version,
                    "capabilities": {
                        "logging": {},
                        "resources": {},
                        "tools": {},
                    },
                    "serverInfo": {
                        "name": "shadcn-dioxus",
                        "version": env!("CARGO_PKG_VERSION"),
                    },
                });
                if let Some(id) = req.id {
                    self.transport.write_message(&success_response(id, result))?;
                }
            }
            "notifications/initialized" | "initialized" => {
                self.initialized = true;
            }
            "ping" => {
                if let Some(id) = req.id {
                    self.transport.write_message(&success_response(id, json!({})))?;
                }
            }
            "logging/setLevel" => {
                let level_str = req
                    .params
                    .as_ref()
                    .and_then(|p| p.get("level"))
                    .and_then(Value::as_str);
                match level_str.and_then(LogLevel::parse) {
                    Some(level) => {
                        self.min_log_level = level;
                        if let Some(id) = req.id {
                            self.transport.write_message(&success_response(id, json!({})))?;
                        }
                    }
                    None => {
                        if let Some(id) = req.id {
                            let err = error_response(
                                id,
                                ERR_INVALID_PARAMS,
                                "Invalid params: `level` must be one of debug, info, notice, warning, error, critical, alert, emergency",
                                None,
                            );
                            self.transport.write_message(&err)?;
                        }
                    }
                }
            }
            "tools/list" => {
                if let Some(id) = req.id {
                    let result = json!({ "tools": list_tools() });
                    self.transport.write_message(&success_response(id, result))?;
                }
            }
            "tools/call" => {
                let name = req
                    .params
                    .as_ref()
                    .and_then(|p| p.get("name"))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty());

                let Some(tool_name) = name else {
                    if let Some(id) = req.id {
                        let err = error_response(
                            id,
                            ERR_INVALID_PARAMS,
                            "Invalid params: missing required string field `name`",
                            None,
                        );
                        self.transport.write_message(&err)?;
                    }
                    return Ok(());
                };

                let arguments = req
                    .params
                    .as_ref()
                    .and_then(|p| p.get("arguments"))
                    .cloned()
                    .unwrap_or_else(|| json!({}));

                if !arguments.is_object() {
                    if let Some(id) = req.id {
                        let err = error_response(
                            id,
                            ERR_INVALID_PARAMS,
                            "Invalid params: `arguments` must be a JSON object",
                            None,
                        );
                        self.transport.write_message(&err)?;
                    }
                    return Ok(());
                }

                let min_level = self.min_log_level;
                let transport = &mut self.transport;
                let ctx = &self.ctx;
                let mut write_err: Option<io::Error> = None;

                let result = call_tool(ctx, tool_name, arguments, &mut |level, logger, data| {
                    if write_err.is_none() && level >= min_level {
                        let notif = log_notification(level, logger, data);
                        if let Err(err) = transport.write_message(&notif) {
                            write_err = Some(err);
                        }
                    }
                });

                if let Some(err) = write_err {
                    return Err(err);
                }

                if let Some(id) = req.id {
                    self.transport.write_message(&success_response(id, result))?;
                }
            }
            other => {
                if let Some(id) = req.id {
                    let err = error_response(
                        id,
                        ERR_METHOD_NOT_FOUND,
                        format!("Method not found: {other}"),
                        None,
                    );
                    self.transport.write_message(&err)?;
                }
            }
        }
        Ok(())
    }
}
