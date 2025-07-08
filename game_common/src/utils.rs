use std::collections::HashMap;
use std::path::Path;
use std::fs::read_to_string;
use std::io::Error as IOError;
use serde_yaml::{Value, Error as YamlError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("File IO error: {0}")]
    Io(#[from] IOError),
    #[error("Yaml parse error: {0}")]
    Yaml(#[from] YamlError)
}

pub fn load_config(filepath: &Path) -> Result<HashMap<String, Value>, ConfigError> {
    let file_content = read_to_string(filepath)?;
    let config: HashMap<String, Value> = serde_yaml::from_str(&file_content)?;
    Ok(config)
}
