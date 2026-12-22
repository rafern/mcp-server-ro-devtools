mod tools;

use rmcp::{ErrorData, ServiceExt, handler::server::wrapper::Parameters, model::CallToolResult, tool, tool_router, transport};

#[derive(Clone)]
struct RoDevtoolsRouter;

#[tool_router(server_handler)]
impl RoDevtoolsRouter {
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
