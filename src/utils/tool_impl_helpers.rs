use std::fmt::Display;

use rmcp::{ErrorData, model::CallToolResult};
use serde_json::{Map, Value};

pub enum ToolResultError {
    // TODO remove ToolErrorMessage, rename ToolErrorMessageWithValue to
    //      ToolErrorMessage
    ToolErrorMessage(String),
    ToolErrorMessageWithValue {
        message: String,
        value: Value,
    },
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

pub type ToolResultEntries = Vec<(String, Value)>;
pub type ToolResult = Result<ToolResultEntries, ToolResultError>;
pub type WrappedToolResult = Result<CallToolResult, ErrorData>;

pub fn tool_result(success: bool, entries: ToolResultEntries) -> CallToolResult {
    let mut map = Map::new();
    map.insert(String::from("success"), Value::Bool(success));

    for entry in entries {
        map.insert(entry.0, entry.1);
    }

    CallToolResult::structured(Value::Object(map))
}

pub fn tool_result_failure(err: ToolResultError) -> Result<CallToolResult, ErrorData> {
    match err {
        ToolResultError::ToolErrorMessage(message) => Ok(tool_result(false, vec![
            ("error_message".into(), Value::String(message)),
        ])),
        ToolResultError::ToolErrorMessageWithValue { message, value } => Ok(tool_result(false, vec![
            ("error_message".into(), Value::String(message)),
            ("value".into(), value),
        ])),
        ToolResultError::ProtocolParamError { message, data } => {
            Err(ErrorData::invalid_params(message, data))
        }
    }
}

pub fn tool_result_success(entries: ToolResultEntries) -> CallToolResult {
    tool_result(true, entries)
}

pub fn tool_handler_wrapper<F: FnOnce() -> ToolResult>(handler: F) -> WrappedToolResult {
    match handler() {
        Ok(entries) => Ok(tool_result_success(entries)),
        Err(err) => tool_result_failure(err),
    }
}
