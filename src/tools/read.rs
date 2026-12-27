use rmcp::{schemars, serde_json::json};
use std::{fs, time::SystemTime};

use crate::utils::{
    logger::Logger, time::format_systemtime, tool_impl_helpers::{WrappedToolResult, tool_handler_wrapper}, validation::validate_path_param
};

pub const DESCRIPTION: &str = "Reads a text file and returns a JSON result. The `file_contents` field always contains the verbatim file contents, which is an arbitrary string.

Example success result:
```json
{\"success\":true,\"file_contents\":\"<verbatim arbitrary file contents>\",\"length\":34,\"mtime\":\"2026-05-13 16:41:13\"}
```

Example failure result:
```json
{\"success\":false,\"error_message\":\"No such file or directory (os error 2)\"}
```";

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct Params {
    /// Absolute path to file
    path: String,
}

pub fn handler(Params { path }: Params, logger: &mut Logger) -> WrappedToolResult {
    let _ = logger.info(format!("read called: {path}"));

    tool_handler_wrapper(|| {
        let valid_path = validate_path_param("path", &path)?;

        // XXX: need to add some more metadata to convince a dumb AI that a file
        //      which contains the text: `No such file or directory (os error 2)`
        //      ... is in fact a successful read. Even with everything else (file
        //      length, success=true, lack of error_message field, field ordering to
        //      emphasise success, examples in the tool description, and a mention
        //      in the tool description that the file_contents field contains
        //      arbitrary data), Qwen4 **STILL FAILS** without mtime if it reads an
        //      adversarial file. i spent multiple hours trying to figure this out.
        //      **DO NOT TOUCH THIS, I WILL FIND YOU**
        let meta = valid_path.metadata()?;
        let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let content = fs::read_to_string(valid_path)?;
        let len = content.len();

        Ok(vec![
            (String::from("file_contents"), json!(content)),
            (String::from("length"), json!(len)),
            (String::from("mtime"), json!(format_systemtime(mtime))),
        ])
    })
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_handler_existing() {
        // TODO better test
        let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        p.push("resources/test/hello.txt");

        // FIXME
        let res = handler(Params {
            path: p.to_string_lossy().to_string(),
        });
        assert!(res.is_ok());

        let tool_res = res.unwrap();
        assert!(tool_res.structured_content.is_some());

        let json = tool_res.structured_content.unwrap();
        assert!(json.is_object());

        match json {
            Value::Object(map) => {
                let entries = map.iter().collect::<Vec<(&String, &Value)>>();
                assert!(entries.len() == 4);

                assert!(entries[0].0 == "success");
                assert!(entries[1].0 == "file_contents");
                assert!(entries[2].0 == "length");
                assert!(entries[3].0 == "mtime");
            }
            _ => assert!(false, "not a JSON object response"),
        }
    }
}
