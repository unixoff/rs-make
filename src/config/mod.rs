mod conf;
mod yaml_adapter;

use std::path::Path;

pub use conf::Config;

pub fn parser(path: &Path) -> Result<Config, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .ok_or("File has no extension")?;

    match ext {
        "yaml" | "yml" => Ok(yaml_adapter::yaml_adapter(path)),
        _ => Err(format!("Unsupported file type: .{}", ext)),
    }
}
