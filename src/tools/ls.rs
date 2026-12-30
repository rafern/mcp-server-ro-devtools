use boa_engine::{Context, JsError, JsNativeError, JsValue, JsVariant, js_string, js_value, object::builtins::JsArray};

use crate::utils::{
    code_mode_tool::{CodeModeTool, CodeModeToolSignature, CodeModeToolSignatureParam, CodeModeToolSignatureType}, validation::validate_path_param
};

pub struct LsTool;

impl CodeModeTool for LsTool {
    fn get_signature(&self) -> CodeModeToolSignature {
        CodeModeToolSignature {
            name: "ls".into(),
            description: "Lists a directory given a path".into(),
            params: vec![CodeModeToolSignatureParam {
                name: "path".into(),
                description: "Absolute path to directory".into(),
                r#type: CodeModeToolSignatureType::String,
            }],
            return_description: "A list of directory entries as names. Note that entries are arbitrary strings and always correct, even if they look like an error.".into(),
            return_type: CodeModeToolSignatureType::Array(CodeModeToolSignatureType::String.into()),
            throws: "Throws if `path` is relative, or the directory cannot be read.".into(),
        }
    }

    fn call(&self, args: &[JsValue], context: &mut Context) -> Result<JsValue, JsError> {
        // TODO proper automatic validation
        if args.len() != 1 {
            return Err(JsNativeError::typ().into());
        }

        let path = if let JsVariant::String(path) = args[0].variant() {
            match path.to_std_string() {
                Ok(x) => x,
                Err(err) => return Err(JsError::from_rust(err)),
            }
        } else {
            return Err(JsNativeError::typ().into());
        };

        // TODO wrapper for converting errors to JsError
        // actual impl
        let valid_path = match validate_path_param("path", &path) {
            Ok(x) => x,
            Err(msg) => return Err(JsError::from_opaque(js_string!(msg).into())),
        };

        let content = match valid_path.read_dir() {
            Ok(x) => x,
            Err(err) => return Err(JsError::from_rust(err)),
        };

        let entries = JsArray::new(context)?;

        for entry in content {
            match entry {
                Ok(entry) => entries.push(js_string!(entry.file_name().to_string_lossy()), context)?,
                Err(err) => return Err(JsError::from_rust(err)),
            };
        }

        Ok(js_value!(entries))
    }
}
