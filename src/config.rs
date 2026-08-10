use serde::{Deserialize, Serialize};
use std::{error::Error, fs::File, io::Write, path::PathBuf};

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
  data_path: Option<PathBuf>,
}

impl Config {
  pub fn new() -> Config {
    Self { data_path: None }
  }

  fn default() -> Config {
    Self {
      data_path: Some(PathBuf::from(".").join("src").join("data.json")),
    }
  }

  // TODO: Actually use the results properly
  pub fn load(&mut self, path: &PathBuf) -> Result<(), Box<dyn Error>> {
    if !path.exists() {
      *self = Config::default();

      Ok(())
    } else {
      let raw_contents = std::fs::read_to_string(path)?;
      *self = serde_json::from_str(&raw_contents)?;

      Ok(())
    }
  }

  // TODO: Actually use the results properly 2
  pub fn save(&mut self, path: &PathBuf) -> Result<(), Box<dyn Error>> {
    let contents = serde_json::to_string_pretty(&self).unwrap();
    if !path.exists() {
      let mut config_file = File::create(path).unwrap();
      config_file.write_all(contents.as_bytes()).unwrap();
      config_file.flush().unwrap();

      Ok(())
    } else {
      eprintln!("No config file on that path.");
      Ok(())
    }
  }
}
