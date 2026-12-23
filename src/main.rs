mod tools;
mod utils;

use rmcp::{
    ErrorData, ServiceExt, handler::server::wrapper::Parameters, model::CallToolResult, tool,
    tool_router, transport,
};

#[derive(Clone)]
struct RoDevtoolsRouter;

// TODO use json schemas so that you don't have to manually write examples of
//      how to use a tool every time. this might even remove the need to include
//      mtime in the read tool, since the tool has usage in more standard format

// TODO implement code mode. nobody supports passing outputSchema to LLMs, and
//      native tool calling is very inneficient

#[tool_router(server_handler)]
impl RoDevtoolsRouter {
    #[tool(description = tools::code_mode::DESCRIPTION)]
    fn code_mode(&self, params: Parameters<tools::code_mode::Params>) -> Result<CallToolResult, ErrorData> {
        tools::code_mode::handler(params.0)
    }

    #[tool(description = tools::ls::DESCRIPTION)]
    fn ls(&self, params: Parameters<tools::ls::Params>) -> Result<CallToolResult, ErrorData> {
        tools::ls::handler(params.0)
    }

    #[tool(description = tools::read::DESCRIPTION)]
    fn read(&self, params: Parameters<tools::read::Params>) -> Result<CallToolResult, ErrorData> {
        tools::read::handler(params.0)
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let service = RoDevtoolsRouter.serve(transport::stdio()).await?;
    service.waiting().await?;
    Ok(())
}
