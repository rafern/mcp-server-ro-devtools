use std::path::{Path, PathBuf};

use serde_json::json;

use crate::utils::tool_impl_helpers::ToolResultError;

pub fn validate_path_param(param_name: &str, value: &str) -> Result<PathBuf, ToolResultError> {
    if value.is_empty() {
        return Err(ToolResultError::ProtocolParamError {
            message: format!("`{param_name}` must be non-empty"),
            data: Some(json!(value)),
        });
    }

    // FIXME: none of these should be protocol errors. make some kind of wrapper
    //        to make it easy to propagate these errors correctly
    let raw_path: &Path = Path::new(value);
    if !raw_path.is_absolute() {
        return Err(ToolResultError::ToolErrorMessage(format!(
            "`{param_name}` must be absolute"
        )));
    }

    match raw_path.canonicalize() {
        Ok(path) => {
            // TODO: check if in allowed subdirectory
            Ok(path)
        }
        Err(err) => Err(ToolResultError::ToolErrorMessage(format!(
            "`{param_name}` is invalid ({err})"
        ))),
    }
}
