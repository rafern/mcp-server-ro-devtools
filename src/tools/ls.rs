use std::borrow::Cow;

use rmcp::{ErrorData, handler::server::router::tool::{SyncTool, ToolBase}, schemars};

use crate::{RoDevtoolsServer, utils::{
    tool_impl_helpers::ToolResult,
    validation::validate_path_param,
}};

// FIXME qwen4 still fails with adversarial file names (e.g.
//       "No such file or directory (os error 2)"). might be necessary to always
//       include extra metadata

#[derive(serde::Deserialize, schemars::JsonSchema, Default)]
pub struct LsToolInput {
    /// Absolute path to directory
    path: String,
}

#[derive(serde::Serialize, schemars::JsonSchema)]
pub enum LsToolOutput {
    Success {
        /// A list of directory entries. May contain arbitrary data
        dir_entries: Vec<String>
    },
    Failure {
        /// An error message
        err_msg: String
    }
}

pub struct LsTool;

impl LsTool {
    fn invoke_inner(param: <LsTool as ToolBase>::Parameter) -> ToolResult {

    }
}

impl ToolBase for LsTool {
    type Parameter = LsToolInput;
    type Output = LsToolOutput;
    type Error = ErrorData;

    fn name() -> Cow<'static, str> {
        "ls".into()
    }

    fn description() -> Option<Cow<'static, str>> {
        Some("Lists a directory and returns a JSON result.".into())
    }
}

impl SyncTool<RoDevtoolsServer> for LsTool {
    fn invoke(_service: &RoDevtoolsServer, param: Self::Parameter) -> Result<Self::Output, Self::Error> {
        // TODO metadata? i feel like this could backfire by blowing up token usage,
        //      but at the same time it's genuinely useful sometimes. maybe as an
        //      optional flag that defaults to false?
        let valid_path = validate_path_param("path", &param.path)?;
        let content = valid_path.read_dir()?;
        let mut dir_entries: Vec<String> = Vec::new();

        for entry in content {
            dir_entries.push(entry?.file_name().to_string_lossy().into());
        }

        Ok(LsToolOutput::Success { dir_entries })
    }
}
