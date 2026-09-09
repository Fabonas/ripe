use thiserror::Error;

pub type InputResult<T> = std::result::Result<T, InputError>;

pub type StorageResult<T> = std::result::Result<T, StorageError>;

pub type SetupResult<T> = std::result::Result<T, SetupError>;

pub type RunResult<T> = std::result::Result<T, RunError>;

#[derive(Debug, Error)]
pub enum InputError {
  #[error("The option {0} is given twice. Give it only once.")]
  AttributeSet(String),

  #[error("This command takes {0} arguments, but you have provided {1} arguments.")]
  InvalidNumberOfArguments(i64, i64),

  #[error("Argument {0} is missing. Type 'help <command>' for the argument order.")]
  MissingArgument(usize),

  #[error("Unknown option '{0}'. Type 'help <command>' for the valid options.")]
  InvalidAttribute(String),

  #[error("Unknown command '{0}'. Type 'help' for the command list.")]
  InvalidCommand(String),

  #[error("The amount must be 0 or more.")]
  InvalidAmount,

  #[error("Expected a number. {0}")]
  ParseFloat(#[from] std::num::ParseFloatError),

  #[error("Expected a whole number. {0}")]
  ParseInt(#[from] std::num::ParseIntError),

  #[error("Expected true or false. {0}")]
  ParseBool(#[from] std::str::ParseBoolError),

  #[error("No command given. Type 'help' for the command list.")]
  NoCommand,

  #[error("Invalid date format. Expected format: YYYY-MM-DD")]
  InvalidDate(#[from] chrono::ParseError),
}

#[derive(Debug, Error)]
pub enum StorageError {
  #[error("Database error: {0}")]
  Database(#[from] rusqlite::Error),
}

#[derive(Debug, Error)]
pub enum SetupError {
  #[error("Missing database path. Set database_path in src/config.json.")]
  MissingDatabase,

  #[error("Could not read or write: {0}")]
  Io(#[from] std::io::Error),

  #[error("The config file is not valid JSON: {0}")]
  Json(#[from] serde_json::Error),

  #[error("{0}")]
  Storage(#[from] StorageError),
}

/// Temporary: one command can fail on bad input or on a broken database. A12
/// deletes this type, because `help` will return a `Report` instead of an error.
#[derive(Debug, Error)]
pub enum RunError {
  #[error("{0}")]
  Input(#[from] InputError),

  #[error("{0}")]
  Storage(#[from] StorageError),
}
