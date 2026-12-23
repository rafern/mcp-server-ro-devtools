use boa_engine::{Context, Source};
use rmcp::schemars;
use serde_json::Value;

use crate::utils::tool_impl_helpers::{ToolResultError, WrappedToolResult, tool_handler_wrapper};

pub const DESCRIPTION: &str = "Execute JavaScript code in a sandboxed environment, with MCP-like tool-calling.
WIP notice: tool-calling is not implemented yet.";

// FIXME qwen4 still fails with adversarial file names (e.g.
//       "No such file or directory (os error 2)"). might be necessary to always
//       include extra metadata

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct Params {
    /// JavaScript code to execute. The last statement will be returned as a result, similar to Rust, but serialised to a JSON value, or `null` if not serialisable.
    code: String,
}

pub fn handler(Params { code }: Params) -> WrappedToolResult {
    tool_handler_wrapper(|| {
        let mut context = Context::default();
        let result = context.eval(Source::from_bytes(&code));

        match result {
            Ok(val) => {
                // TODO signal non-serialisable values somehow
                let inner = val.to_json(&mut context).unwrap_or(None).unwrap_or(Value::Null);
                Ok(vec![(String::from("return_value"), inner)])
            },
            Err(err) => {
                let inner = err.into_erased(&mut context).to_string();
                Err(ToolResultError::ToolErrorMessage(inner))
            },
        }
    })
}
