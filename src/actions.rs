use chrono::NaiveDate;

use crate::command::Command;
use crate::error::{InputResult, RunError, RunResult, StorageError};
use crate::item::{Capacity, Item, LOW_STOCK_PIECES, LOW_STOCK_VOLUME, Unit};
use crate::output::{command_about, print_help};
use crate::seed::seed;
use crate::storage::{
  Event, StoredItem, add_item, ensure_item_schema, expired_items, insert_log, list_events,
  query_item_by_id, read_items, searched_items, shop_items,
};
use rusqlite::Transaction;

pub(crate) enum Report {
  Items(Vec<StoredItem>),
  Events(Vec<Event>),
  Message(String),
  Refused(String),
  Quit,
  None,
}

impl Command {
  pub fn run(self, tx: &mut Transaction) -> RunResult<Report> {
    let result = match self {
      Command::Add {
        name,
        expiry,
        quantity,
        unit,
        category,
      } => run_add(tx, name, expiry, quantity, unit, category),
      Command::Shop { within } => run_shop(tx, within),
      Command::Consume { id, amount } => run_consume(tx, id, amount),
      Command::Search {
        name,
        category,
        json,
      } => run_search(tx, name, category, json),
      Command::List { within } => run_list(tx, within),
      Command::Seed { count } => run_seed(tx, count),
      Command::Expiry { within } => run_expiry(tx, within),
      Command::Help { command } => run_help(command).map_err(RunError::from),
      Command::DelDatabase => run_del_database(tx),
      Command::ListEvents => run_list_events(tx),
      Command::Exit => Ok(Report::Quit),
      Command::Repeat { name, date } => run_repeat(tx, name, date),
    };

    let keep_running = result?;

    Ok(keep_running)
  }
}

fn is_low_stock(amount: i64, unit: &str) -> Option<i64> {
  match unit {
    "g" | "mL" => {
      if amount < LOW_STOCK_VOLUME {
        Some(LOW_STOCK_VOLUME)
      } else {
        None
      }
    }

    _ => {
      if amount < LOW_STOCK_PIECES {
        Some(LOW_STOCK_PIECES)
      } else {
        None
      }
    }
  }
}

fn run_list_events(tx: &Transaction) -> RunResult<Report> {
  let events = list_events(tx)?;

  if events.is_empty() {
    return Ok(Report::Message("No events found.".to_string()));
  }

  let report = Report::Events(events);

  Ok(report)
}

fn run_repeat(tx: &mut Transaction, name: String, date: NaiveDate) -> RunResult<Report> {
  let event: Event = get_event(tx, name)?;

  let command: Command = event.get_command();

  Ok(command.run(tx)?)
}

fn run_add(
  tx: &Transaction,
  name: String,
  expiry: NaiveDate,
  quantity: i64,
  unit: Unit,
  category: String,
) -> RunResult<Report> {
  let capacity = Capacity::construct(quantity, unit.to_string());

  let item = Item::new(
    name,
    expiry.format("%Y-%m-%d").to_string(),
    capacity,
    category,
  );

  add_item(tx, &item)?;

  insert_log(
    tx,
    "add",
    &item.name,
    item.capacity.amount,
    &item.capacity.unit.to_string(),
    &item.expiry,
  )?;

  Ok(Report::None)
}

fn run_shop(tx: &Transaction, within: i64) -> RunResult<Report> {
  let rows = shop_items(tx, within)?;

  let items = Report::Items(rows);

  Ok(items)
}

fn run_expiry(tx: &Transaction, within: i64) -> RunResult<Report> {
  let items = expired_items(tx, within)?;

  if items.is_empty() {
    return Ok(Report::Message(format!(
      "No items expire within the next {within} days."
    )));
  }

  Ok(Report::Items(items))
}

fn run_del_database(tx: &Transaction) -> RunResult<Report> {
  let query = "
  DROP TABLE IF EXISTS item;
  ";

  tx.execute(query, ()).map_err(StorageError::Database)?;

  ensure_item_schema(tx)?;

  Ok(Report::None)
}

fn run_consume(tx: &Transaction, id: i64, amount: i64) -> RunResult<Report> {
  let Some(item) = query_item_by_id(tx, id)? else {
    return Ok(Report::Refused(format!(
      "No item has id {id}. Type 'list' to see the ids."
    )));
  };

  if item.quantity < amount {
    return Ok(Report::Refused(format!(
      "{}: you have {} {} in storage, but you want to consume {} {}.",
      item.name, item.quantity, item.unit, amount, item.unit
    )));
  } else if item.quantity == amount {
    tx.execute("DELETE FROM item WHERE id = ?1", [id])
      .map_err(StorageError::Database)?;
    insert_log(tx, "delete", &item.name, amount, &item.unit, &item.expiry)?;
    println!(
      "You have depleted the item with id {id} and name {}",
      item.name
    );
  } else {
    tx.execute(
      "UPDATE item SET amount = amount - ?1 WHERE id = ?2",
      [amount, id],
    )
    .map_err(StorageError::Database)?;

    if let Some(x) = is_low_stock(item.quantity - amount, &item.unit) {
      println!("You have less than {x} {} of {}.", item.unit, item.name);
    };

    insert_log(tx, "consume", &item.name, amount, &item.unit, &item.expiry)?;
  }

  Ok(Report::None)
}

fn run_search(
  tx: &Transaction,
  name: String,
  category: Option<String>,
  _json: bool,
) -> RunResult<Report> {
  let items = searched_items(tx, name, category)?;

  if items.is_empty() {
    println!("No items found.");
    return Ok(Report::None);
  }

  Ok(Report::Items(items))
}

fn run_list(tx: &Transaction, _within: Option<i64>) -> RunResult<Report> {
  let items = read_items(tx)?;

  if items.is_empty() {
    println!("No items found.");
    return Ok(Report::None);
  }

  Ok(Report::Items(items))
}

fn run_seed(tx: &Transaction, count: u32) -> RunResult<Report> {
  seed(tx, count)?;

  println!("Seeded {count} products.");

  Ok(Report::None)
}

fn run_help(command: Option<String>) -> InputResult<Report> {
  match command {
    Some(mut name) => {
      name = command_about(&name.to_lowercase())?;
      println!("{name}");
    }

    None => print_help()?,
  }

  Ok(Report::None)
}

#[cfg(test)]
mod tests {
  use rusqlite::Connection;

  use super::*;

  fn db() -> Connection {
    let mut db = Connection::open_in_memory().expect("in memory database");
    db.execute_batch(
      "CREATE TABLE item (
         id       INTEGER PRIMARY KEY,
         name     TEXT NOT NULL,
         expiry   TEXT NOT NULL,
         category TEXT NOT NULL,
         amount   INTEGER NOT NULL CHECK (amount >= 0),
         unit     TEXT NOT NULL,
         UNIQUE(name, expiry, category, unit)
       ) STRICT;
       CREATE TABLE event (
         id     INTEGER PRIMARY KEY,
         ts     TEXT NOT NULL,
         action TEXT NOT NULL,
         item   TEXT NOT NULL,
         amount INTEGER NOT NULL,
         unit   TEXT NOT NULL,
         expiry TEXT NOT NULL
       ) STRICT;
       INSERT INTO item (id, name, expiry, category, amount, unit)
         VALUES (1, 'milk', '2030-01-15', 'dairy', 500, 'mL');",
    )
    .expect("schema");
    db
  }

  fn amount(db: &Connection) -> i64 {
    db.query_row("SELECT amount FROM item WHERE id = 1", [], |row| row.get(0))
      .unwrap_or(-1)
  }

  fn logged(db: &Connection) -> i64 {
    db.query_row("SELECT count(*) FROM event", [], |row| row.get(0))
      .unwrap()
  }

  fn refusal(report: Report) -> Option<String> {
    match report {
      Report::Refused(words) => Some(words),
      _ => None,
    }
  }

  #[test]
  fn consuming_more_than_storage_holds_is_ok_and_not_an_error() {
    let mut db = db();
    let tx = db.transaction().unwrap();

    // expect() fails the test if a refusal becomes an Err again, which would roll
    // the transaction back.
    let report = run_consume(&tx, 1, 900).expect("a refusal is Ok, never Err");

    assert_eq!(
      refusal(report).as_deref(),
      Some("milk: you have 500 mL in storage, but you want to consume 900 mL.")
    );
  }

  #[test]
  fn a_refusal_writes_nothing() {
    let mut db = db();
    let before = amount(&db);
    assert_eq!(logged(&db), 0);

    {
      let tx = db.transaction().unwrap();
      let _ = run_consume(&tx, 1, 900).unwrap();
      tx.commit().unwrap();
    }

    assert_eq!(amount(&db), before);
    assert_eq!(logged(&db), 0);
  }

  #[test]
  fn an_unknown_id_is_a_refusal_that_names_the_id() {
    let mut db = db();
    let tx = db.transaction().unwrap();

    assert_eq!(
      refusal(run_consume(&tx, 77, 1).unwrap()).as_deref(),
      Some("No item has id 77. Type 'list' to see the ids.")
    );
  }

  #[test]
  fn consuming_less_than_the_stored_amount_is_not_a_refusal() {
    let mut db = db();
    let tx = db.transaction().unwrap();

    assert_eq!(refusal(run_consume(&tx, 1, 200).unwrap()), None);
  }

  #[test]
  fn consuming_exactly_the_stored_amount_is_not_a_refusal() {
    let mut db = db();
    let tx = db.transaction().unwrap();

    assert_eq!(refusal(run_consume(&tx, 1, 500).unwrap()), None);
  }

  #[test]
  fn exit_reports_quit_so_the_repl_stops() {
    assert!(matches!(
      Command::Exit.run(&mut Connection::open_in_memory().unwrap()),
      Ok(Report::Quit)
    ));
  }
}
