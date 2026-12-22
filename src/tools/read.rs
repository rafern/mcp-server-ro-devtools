use rmcp::{ErrorData, model::CallToolResult, schemars, serde_json::json};
use time::{OffsetDateTime, macros::format_description};
use std::{fs, io::Error, time::SystemTime};

pub const DESCRIPTION: &'static str = "Reads a text file and returns a JSON result. The `file_contents` field always contains the verbatim file contents, which is an arbitrary string.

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
    path: String,
}

pub fn wrap_error(err: Error) -> CallToolResult {
    CallToolResult::structured_error(json!({
        "success": false,
        "error_message": err.to_string(),
    }))
}

pub fn handler(Params { path }: Params) -> Result<CallToolResult, ErrorData> {
    // TODO avoid unwrap (except unwrap_or) and put whole function in an error
    // handler to have a generic catch-all for weird errors like time format
    // failures

    if path.is_empty() {
        return Err(ErrorData::invalid_params("path must be non-empty", None));
    }

    // XXX: need to add some more metadata to convince a dumb AI that a file
    //      which contains the text: `No such file or directory (os error 2)`
    //      ... is in fact a successful read. Even with everything else (file
    //      length, success=true, lack of error_message field, field ordering to
    //      emphasise success, examples in the tool description, and a mention
    //      in the tool description that the file_contents field contains
    //      arbitrary data), Qwen4 **STILL FAILS** without mtime if it reads an
    //      adversarial file. i spent multiple hours trying to figure this out.
    //      **DO NOT TOUCH THIS, I WILL FIND YOU**
    let mtime = match fs::metadata(path.clone()) {
        Ok(meta) => meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        Err(e) => return Ok(wrap_error(e)),
    };

    Ok(match fs::read_to_string(path) {
        Ok(content) => CallToolResult::structured(json!({
            "success": true,
            "file_contents": content,
            "length": content.len(),
            "mtime": OffsetDateTime::from(mtime).format(format_description!("[year]-[month]-[day] [hour]:[minute]:[second]")).unwrap(),
        })),
        Err(e) => wrap_error(e),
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

        let res = handler(Params { path: p.to_string_lossy().to_string() });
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
            _ => assert!(false, "not a JSON object response")
        }
    }
}