use boa_engine::{Context, JsObject, JsValue, Module, NativeFunction, Source, builtins::promise::PromiseState, js_string, object::FunctionObjectBuilder, property::{Attribute, PropertyDescriptor, PropertyKey}};
use rmcp::schemars;
use serde_json::Value;

use crate::{tools::ls::LsTool, utils::{code_mode_tool::CodeModeTool, logger::Logger, tool_impl_helpers::{ToolResultError, WrappedToolResult, tool_handler_wrapper}}};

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

// FIXME i hate this so much, but values captured by closures for
//       NativeJsFunction need static lifetimes. how are you supposed to do
//       literally anything without globals???
const TOOLS: &[&dyn CodeModeTool] = &[&LsTool];

enum CodeModeResult {
    SuccessValue(Option<Value>),
    FailureValue(Option<Value>),
    PendingValue,
}

impl Into<Result<Value, ToolResultError>> for CodeModeResult {
    fn into(self) -> Result<Value, ToolResultError> {
        match self {
            CodeModeResult::SuccessValue(value) => Ok(value.unwrap_or(Value::Null)),
            CodeModeResult::FailureValue(value) => Err(
                ToolResultError::ToolErrorMessageWithValue {
                    message: "Runtime error: rejected Promise returned".into(),
                    value: value.unwrap_or(Value::Null)
                }
            ),
            CodeModeResult::PendingValue => Err(
                ToolResultError::ToolErrorMessage("Runtime error: pending Promise returned".into())
            ),
        }
    }
}

fn val_to_codemode_result(mut val: JsValue, context: &mut Context, mut is_error: bool) -> CodeModeResult {
    while let Some(promise) = val.as_promise() {
        match promise.state() {
            PromiseState::Pending => return CodeModeResult::PendingValue,
            PromiseState::Fulfilled(wrapped_val) => val = wrapped_val,
            PromiseState::Rejected(wrapped_val) => {
                val = wrapped_val;
                is_error = true;
            },
        }
    }

    if is_error {
        CodeModeResult::FailureValue(val.to_json(context).unwrap_or(None))
    } else {
        CodeModeResult::SuccessValue(val.to_json(context).unwrap_or(None))
    }
}

fn populate_context(tools: &'static [&'static dyn CodeModeTool]) -> Result<Context, ToolResultError> {
    let mut context = Context::default();
    let tools_obj = JsObject::with_null_proto();

    assert!(!tools_obj.insert_property(
        PropertyKey::String("search".into()),
        PropertyDescriptor::builder().writable(false).enumerable(false).configurable(false).value(FunctionObjectBuilder::new(
            context.realm(),
            NativeFunction::from_fn_ptr(|_this, args, context| {
                todo!()
            }),
        ).name("search").build())
    ), "`search` tool already defined");

    assert!(!tools_obj.insert_property(
        PropertyKey::String("info".into()),
        PropertyDescriptor::builder().writable(false).enumerable(false).configurable(false).value(FunctionObjectBuilder::new(
            context.realm(),
            NativeFunction::from_fn_ptr(|_this, args, context| {
                todo!()
            }),
        ).name("info").build())
    ), "`info` tool already defined");

    for tool in tools {
        let sig = tool.get_signature();
        let func = FunctionObjectBuilder::new(
            context.realm(),
            NativeFunction::from_copy_closure(|_this, args, context| {
                tool.call(args, context)
            }),
        ).name(sig.name.clone()).build();
        let key = PropertyKey::String(sig.name.into());
        let prop = PropertyDescriptor::builder().writable(false).enumerable(false).configurable(false).value(func);
        tools_obj.insert_property(key, prop);
    }

    context.register_global_property(js_string!("tools"), tools_obj, Attribute::READONLY | Attribute::ENUMERABLE | Attribute::PERMANENT)?;
    Ok(context)
}

fn eval_module(code: String, logger: &mut Logger) -> Result<Value, ToolResultError> {
    let _ = logger.debug("pre-context".into());
    let mut context = populate_context(TOOLS)?;
    let _ = logger.debug("post-context".into());

    let source = Source::from_bytes(&code);
    // TODO define realm (None here) to include custom functions, or add it
    //      to the context itself, not 100% sure how it's done
    let module = Module::parse(source, None, &mut context)?;
    let _ = logger.debug("post-module.parse".into());
    let promise = module.load_link_evaluate(&mut context);
    let _ = logger.debug("post-module.load_link_evaluate".into());

    context.run_jobs()?;
    let _ = logger.debug("post-context.run_jobs".into());

    match promise.state() {
        PromiseState::Pending => {
            CodeModeResult::PendingValue.into()
        },
        PromiseState::Fulfilled(_) => {
            // XXX the promise value is always undefined (unlike errors from
            //     rejections/throws), so get the default export instead
            match module.namespace(&mut context).get(js_string!("default"), &mut context) {
                Ok(val) => val_to_codemode_result(val, &mut context, false).into(),
                Err(_) => Ok(Value::Null),
            }
        },
        PromiseState::Rejected(val) => {
            val_to_codemode_result(val, &mut context, true).into()
        },
    }
}

pub fn handler(Params { code }: Params, logger: &mut Logger) -> WrappedToolResult {
    let _ = logger.info(format!("code_mode called: {code}"));

    tool_handler_wrapper(|| {
        match eval_module(code, logger) {
            Ok(val) => Ok(vec![(String::from("return_value"), val)]),
            Err(err) => Err(err),
        }
    })
}

// TODO more tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_ctx_hang() {
        // because of bad API design, some builder structs will panic if some
        // properties are not set. in case the API changes in the future and new
        // panic-causing properties are added which are not set by default, just
        // try populating a context without using it to test if it's fine.
        let _ = populate_context(TOOLS);
    }
}