use std::path::PathBuf;

use rusqlite::Connection;

use crate::config::Config;
use crate::error::{SetupError, SetupResult, StorageError};
use crate::storage::{ensure_item_schema, ensure_log_schema};

pub struct App {
  config: Config,
  storage: Connection,
}

impl App {
  pub fn load_config(path: PathBuf) -> SetupResult<Self> {
    let mut config: Config = Config::new();
    config = config.load(&path)?;

    let path = config
      .database_path
      .as_ref()
      .ok_or(SetupError::MissingDatabase)?;

    // `?` converts one step only. `Connection::open` gives a rusqlite error, so name
    // the first step here. The second step, StorageError -> SetupError, is automatic.
    let storage = Connection::open(path).map_err(StorageError::from)?;

    ensure_item_schema(&storage)?;
    ensure_log_schema(&storage)?;

    let storage: Connection = storage;

    Ok(Self { config, storage })
  }

  pub fn storage(&mut self) -> &mut Connection {
    &mut self.storage
  }
}
