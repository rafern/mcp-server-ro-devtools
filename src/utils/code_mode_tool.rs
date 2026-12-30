use boa_engine::{Context, JsError, JsValue};

// TODO automatic argument validation. use serde somehow?

#[allow(dead_code)]
pub enum CodeModeToolSignatureType {
    // primitives
    Undefined,
    Null,
    Boolean,
    Number,
    BigInt,
    Object, // XXX this is a generic object, use Record for matching shapes
    Symbol,
    String,
    // composites
    Union(Vec<CodeModeToolSignatureType>),
    Record(Vec<(String, CodeModeToolSignatureType)>),
    Tuple(Vec<CodeModeToolSignatureType>),
    Array(Box<CodeModeToolSignatureType>),
    // TODO native objects? is that even needed?
}

#[allow(dead_code)]
pub struct CodeModeToolSignatureParam {
    pub name: String,
    pub description: String,
    pub r#type: CodeModeToolSignatureType,
}

#[allow(dead_code)]
pub struct CodeModeToolSignature {
    pub name: String,
    pub description: String,
    pub params: Vec<CodeModeToolSignatureParam>,
    pub return_description: String,
    pub return_type: CodeModeToolSignatureType,
    pub throws: String,
}

pub trait CodeModeTool {
    fn get_signature(&self) -> CodeModeToolSignature;
    // TODO arguments
    fn call(&self, args: &[JsValue], context: &mut Context) -> Result<JsValue, JsError>;
}