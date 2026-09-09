mod actions;
mod command;
mod config;
mod date_parsing;
mod error;
mod item;
mod output;
mod seed;
mod setup;
mod storage;

use command::Command;
use rusqlite::{Connection, Transaction};
use std::{
  io::{self, BufRead, Stdin, Write},
  path::PathBuf,
  process::ExitCode,
};

use crate::{
  error::{RunError, StorageError},
  output::render,
  setup::App,
};

fn main() -> ExitCode {
  let app = match App::load_config(PathBuf::from(".").join("src").join("config.json")) {
    Ok(app) => app,
    Err(error) => {
      eprintln!("Error: {error}");
      return ExitCode::FAILURE;
    }
  };

  match run(app) {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("Error: {error}");
      ExitCode::FAILURE
    }
  }
}

fn run(mut app: App) -> Result<(), StorageError> {
  let stdin = io::stdin();

  let mut handle = stdin.lock();
  println!(
    "Available commands: add, shop, consume, expiry, search, list, seed, help, exit, delete_database"
  );
  println!("Type 'help' or 'help <command>' for details.");

  loop {
    print!("ripe> ");
    if let Err(e) = io::stdout().flush() {
      eprintln!("Error flushing stdout: {}", e);
      break;
    }

    let mut line = String::new();

    let line_len = match handle.read_line(&mut line) {
      Err(e) => {
        eprintln!("Error reading line: {}", e);
        break;
      }
      Ok(len) => len,
    };

    if line_len == 0 {
      break;
    }

    let command = match line.parse::<Command>() {
      Ok(cmd) => cmd,
      Err(error) => {
        println!("{error}");
        continue;
      }
    };

    let storage: &mut Connection = app.storage();

    let mut tx = storage.transaction()?;
    let run_result = command.run(&mut tx);
    tx.commit()?;

    match run_result {
      Err(RunError::Input(error)) => {
        println!("{error}");
        continue;
      }

      Err(RunError::Storage(error)) => return Err(error),
      Ok(report) => {
        if !render(report) {
          break;
        }
      }
    }
  }

  Ok(())
}
