mod tools;
mod utils;

use rmcp::{
    ServerHandler, ServiceExt, handler::server::tool::ToolRouter, tool_handler, transport
};

use crate::tools::ls::LsTool;

#[derive(Clone)]
struct RoDevtoolsServer {
    tool_router: ToolRouter<Self>,
}

// TODO use json schemas so that you don't have to manually write examples of
//      how to use a tool every time. this might even remove the need to include
//      mtime in the read tool, since the tool has usage in more standard format

// TODO implement code mode. nobody supports passing outputSchema to LLMs, and
//      native tool calling is very inneficient

impl RoDevtoolsServer {
    pub fn new() -> Self {
        Self {
            tool_router: ToolRouter::new()
                .with_sync_tool::<LsTool>()
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for RoDevtoolsServer { }

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let service = RoDevtoolsServer::new().serve(transport::stdio()).await?;
    service.waiting().await?;
    Ok(())
}
