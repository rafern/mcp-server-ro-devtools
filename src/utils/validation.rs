use std::path::{Path, PathBuf};

pub fn validate_path_param(param_name: &str, value: &str) -> Result<PathBuf, String> {
    if value.is_empty() {
        return Err(format!("`{param_name}` must be non-empty"));
    }

    // FIXME: none of these should be protocol errors. make some kind of wrapper
    //        to make it easy to propagate these errors correctly
    let raw_path: &Path = Path::new(value);
    if !raw_path.is_absolute() {
        return Err(format!("`{param_name}` must be absolute"));
    }

    match raw_path.canonicalize() {
        Ok(path) => {
            // TODO: check if in allowed subdirectory
            Ok(path)
        }
        Err(err) => Err(format!("`{param_name}` is invalid ({err})")),
    }
}
