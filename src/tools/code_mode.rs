use boa_engine::{Context, JsValue, Module, Source, builtins::promise::PromiseState, js_string};
use rmcp::schemars;
use serde_json::Value;

use crate::utils::{logger::Logger, tool_impl_helpers::{ToolResultError, WrappedToolResult, tool_handler_wrapper}};

pub const DESCRIPTION: &str = "Execute JavaScript code in a sandboxed environment, with MCP-like tool-calling.
WIP notice: tool-calling is not implemented yet.";

// TODO tool-calling. need:
// - a code mode tool registry
// - a function that searches tools
// - a function that lists tools (name only)
// - a function that returns tool usage given name (schemas and description)
// - a function that calls a tool
// ... however, what if tools are just plain JS functions implemented in rust,
// instead of having to go through multiple layers of serialisation just to,
// e.g., read a file? How would they be described to the LLM though, typescript
// signatures + a description?

// FIXME i want to be able to use the last statement as a result, instead of
//       having to tell the LLM to use export default. this will require parsing
//       the code to an AST, then automatically wrapping the last statement in
//       an `export default` statement, and disallowing any other export/import
//       use. the problem is that i can't find a way to turn an AST into actual
//       VM code and execute it

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct Params {
    /// JavaScript code to execute as a module. The default export will be returned as a result, but serialised to a JSON value, or `null` if not serialisable. E.g. `export default (1+1)` will return `2`.
    code: String,
}

enum CodeModeResult {
    SuccessValue { value: Option<Value> },
    FailureValue { message: String, value: Option<Value> },
}

fn val_to_codemode_result(mut val: JsValue, context: &mut Context, mut is_error: bool) -> CodeModeResult {
    while let Some(promise) = val.as_promise() {
        match promise.state() {
            PromiseState::Pending => return CodeModeResult::FailureValue {
                message: "Runtime error: pending Promise returned".into(),
                value: None
            },
            PromiseState::Fulfilled(wrapped_val) => val = wrapped_val,
            PromiseState::Rejected(wrapped_val) => {
                val = wrapped_val;
                is_error = true;
            },
        }
    }

    if is_error {
        CodeModeResult::FailureValue {
            message: "Runtime error: rejected Promise returned".into(),
            value: val.to_json(context).unwrap_or(None)
        }
    } else {
        CodeModeResult::SuccessValue {
            value: val.to_json(context).unwrap_or(None)
        }
    }
}

fn codemode_result_to_tool_result(res: CodeModeResult) -> Result<Value, ToolResultError> {
    match res {
        CodeModeResult::SuccessValue { value } => Ok(value.unwrap_or(Value::Null)),
        CodeModeResult::FailureValue { message, value } => Err(
            ToolResultError::ToolErrorMessageWithValue {
                message,
                value: value.unwrap_or(Value::Null)
            }
        ),
    }
}

fn eval_module(code: String) -> Result<Value, ToolResultError> {
    let mut context = Context::default();
    let source = Source::from_bytes(&code);
    // TODO define realm (None here) to include custom functions, or add it
    //      to the context itself, not 100% sure how it's done
    let module = Module::parse(source, None, &mut context)?;
    let promise = module.load_link_evaluate(&mut context);

    context.run_jobs()?;

    match promise.state() {
        PromiseState::Pending => {
            Err(ToolResultError::ToolErrorMessage("Runtime error: module didn't execute".into()))
        },
        PromiseState::Fulfilled(_) => {
            // TODO signal non-serialisable values somehow (maybe
            //      "is_undefined" field, or explain that missing=undefined
            //      in the tool definition?)
            match module.namespace(&mut context).get(js_string!("default"), &mut context) {
                Ok(val) => codemode_result_to_tool_result(val_to_codemode_result(val, &mut context, false)),
                Err(_) => Ok(Value::Null),
            }
        },
        PromiseState::Rejected(val) => {
            // TODO signal non-serialisable values somehow
            codemode_result_to_tool_result(val_to_codemode_result(val, &mut context, true))
        },
    }
}

pub fn handler(Params { code }: Params, logger: &mut Logger) -> WrappedToolResult {
    let _ = logger.info(format!("code_mode called: {code}"));

    tool_handler_wrapper(|| {
        match eval_module(code) {
            Ok(val) => Ok(vec![(String::from("return_value"), val)]),
            Err(err) => Err(err),
        }
    })
}
