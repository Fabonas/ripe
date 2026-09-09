use serde::{Deserialize, Serialize};
use std::{fs::File, io::Write, path::PathBuf};

use crate::error::SetupResult;

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
  pub database_path: Option<PathBuf>,
}

impl Config {
  pub fn new() -> Config {
    Self {
      database_path: None,
    }
  }

  fn default() -> Config {
    Self {
      database_path: Some(PathBuf::from(".").join("src").join("data.json")),
    }
  }

  pub fn load(&mut self, path: &PathBuf) -> SetupResult<Config> {
    let new_config = match path.exists() {
      true => {
        let raw_contents = std::fs::read_to_string(path)?;
        let parsed_contents: Config = serde_json::from_str(&raw_contents)?;
        parsed_contents
      }
      false => Config::default(),
    };

    Ok(new_config)
  }

  pub fn save(&mut self, path: &PathBuf) -> SetupResult<()> {
    let contents = serde_json::to_string_pretty(&self)?;
    let mut config_file = File::create(path)?;
    config_file.write_all(contents.as_bytes())?;
    config_file.flush()?;

    Ok(())
  }
}
