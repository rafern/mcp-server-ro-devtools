use std::fmt::Display;

use rmcp::{ErrorData, model::CallToolResult};
use serde_json::{Map, Value, json};

pub enum ToolResultError {
    ToolErrorMessage(String),
    ProtocolParamError {
        message: String,
        data: Option<Value>,
    },
}

impl<T> From<T> for ToolResultError
where
    T: Display,
{
    fn from(value: T) -> Self {
        ToolResultError::ToolErrorMessage(value.to_string())
    }
}

impl Into<ErrorData> for ToolResultError {
    fn into(self) -> ErrorData {
        match self {
            ToolResultError::ToolErrorMessage(msg) => ErrorData::internal_error(msg, None),
            ToolResultError::ProtocolParamError { message, data } => ErrorData::invalid_params(message, data),
        }
    }
}

pub type ToolResultEntries = Vec<(String, Value)>;
pub type ToolResult = Result<ToolResultEntries, ToolResultError>;
pub type WrappedToolResult = Result<CallToolResult, ErrorData>;

pub fn tool_result_failure(err: ToolResultError) -> Result<CallToolResult, ErrorData> {
    match err {
        ToolResultError::ToolErrorMessage(msg) => Ok(CallToolResult::structured_error(json!({
            "success": false,
            "error_message": msg,
        }))),
        ToolResultError::ProtocolParamError { message, data } => {
            Err(ErrorData::invalid_params(message, data))
        }
    }
}

pub fn tool_result_success(entries: ToolResultEntries) -> CallToolResult {
    let mut map = Map::new();
    map.insert(String::from("success"), Value::Bool(true));

    for entry in entries {
        map.insert(entry.0, entry.1);
    }

    CallToolResult::structured(Value::Object(map))
}

pub fn tool_handler_wrapper<F: FnOnce() -> ToolResult>(handler: F) -> WrappedToolResult {
    match handler() {
        Ok(entries) => Ok(tool_result_success(entries)),
        Err(err) => tool_result_failure(err),
    }
}
