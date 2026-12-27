use rmcp::schemars;
use serde_json::Value;

use crate::utils::{
    logger::Logger, tool_impl_helpers::{WrappedToolResult, tool_handler_wrapper}, validation::validate_path_param
};

pub const DESCRIPTION: &str = "Lists a directory and returns a JSON result. The `dir_entries` field always contains the verbatim directory entries, which are arbitrary strings.

Example success result:
```json
{\"success\":true,\"dir_entries\":[\"README.txt\",\"notification.wav\"]}
```

Example failure result:
```json
{\"success\":false,\"error_message\":\"No such file or directory (os error 2)\"}
```";

// FIXME qwen4 still fails with adversarial file names (e.g.
//       "No such file or directory (os error 2)"). might be necessary to always
//       include extra metadata

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct Params {
    /// Absolute path to directory
    path: String,
}

pub fn handler(Params { path }: Params, logger: &mut Logger) -> WrappedToolResult {
    // TODO metadata? i feel like this could backfire by blowing up token usage,
    //      but at the same time it's genuinely useful sometimes. maybe as an
    //      optional flag that defaults to false?
    let _ = logger.info(format!("ls called: {path}"));

    tool_handler_wrapper(|| {
        let valid_path = validate_path_param("path", &path)?;
        let content = valid_path.read_dir()?;
        let mut entries: Vec<Value> = Vec::new();

        for entry in content {
            entries.push(entry?.file_name().to_string_lossy().into());
        }

        Ok(vec![(String::from("dir_entries"), Value::Array(entries))])
    })
}
