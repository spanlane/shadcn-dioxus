use std::io;

use anyhow::Result;

use crate::cli::{McpArgs, McpCommand};
use crate::commands::resolve_cwd;
use crate::mcp::init::init_mcp_client;
use crate::mcp::server::McpServer;
use crate::mcp::tools::ToolContext;

/// Executes `shadcn-dioxus mcp` (JSON-RPC 2.0 stdio server) or `shadcn-dioxus mcp init`.
pub fn run(args: McpArgs) -> Result<()> {
    match args.command {
        Some(McpCommand::Init(init_args)) => {
            let cwd = resolve_cwd(init_args.cwd.as_ref().or(args.cwd.as_ref()))?;
            let result = init_mcp_client(&cwd, init_args.client)?;
            if !init_args.silent {
                println!(
                    "Configured MCP server `shadcn-dioxus` at {}",
                    result.config_path.display()
                );
            }
            Ok(())
        }
        None => {
            let cwd = resolve_cwd(args.cwd.as_ref())?;
            let ctx = ToolContext {
                cwd,
                registry_override: args.registry,
                proxy: args.proxy,
                env_overrides: None,
            };
            let stdin = io::stdin();
            let stdout = io::stdout();
            let mut server = McpServer::new(stdin.lock(), stdout.lock(), ctx);
            server.run()?;
            Ok(())
        }
    }
}
