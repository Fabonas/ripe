use std::process::Command;

use rusqlite::{Connection, OptionalExtension, Transaction};

use crate::error::StorageResult;
use crate::item::{Item, LOW_STOCK_PIECES, LOW_STOCK_VOLUME};

pub(crate) struct StoredItem {
  pub(crate) id: i64,
  pub(crate) name: String,
  pub(crate) expiry: String,
  pub(crate) category: String,
  pub(crate) quantity: i64,
  pub(crate) unit: String,
}

pub(crate) struct Event {
  pub(crate) id: i64,
  pub(crate) ts: String,
  pub(crate) command: String,
  pub(crate) item: String,
  pub(crate) quantity: i64,
  pub(crate) unit: String,
  pub(crate) expiry: String,
}

impl TryFrom<&rusqlite::Row<'_>> for Event {
  type Error = rusqlite::Error;

  fn try_from(value: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
    let id: i64 = value.get::<_, i64>(0)?;
    let ts: String = value.get::<_, String>(1)?;
    let command: String = value.get::<_, String>(2)?;
    let item: String = value.get::<_, String>(3)?;
    let quantity: i64 = value.get::<_, i64>(4)?;
    let unit: String = value.get::<_, String>(5)?;
    let expiry: String = value.get::<_, String>(6)?;

    Ok(Self {
      id,
      ts,
      command,
      item,
      quantity,
      unit,
      expiry,
    })
  }
}

impl TryFrom<&rusqlite::Row<'_>> for StoredItem {
  type Error = rusqlite::Error;

  fn try_from(value: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
    let id: i64 = value.get::<_, i64>(0)?;
    let name: String = value.get::<_, String>(1)?;
    let expiry: String = value.get::<_, String>(2)?;
    let category: String = value.get::<_, String>(3)?;
    let quantity: i64 = value.get::<_, i64>(4)?;
    let unit: String = value.get::<_, String>(5)?;

    Ok(Self {
      id,
      name,
      expiry,
      category,
      quantity,
      unit,
    })
  }
}

pub(crate) fn read_items(storage: &Connection) -> StorageResult<Vec<StoredItem>> {
  let mut stmt = storage.prepare(
    "SELECT id, name, expiry, category, amount, unit
     FROM item",
  )?;

  let rows: Vec<StoredItem> = stmt
    .query_map((), |row| Ok(StoredItem::try_from(row)?))?
    .collect::<Result<_, _>>()?;

  Ok(rows)
}

pub(crate) fn ensure_log_schema(storage: &Connection) -> StorageResult<()> {
  if !log_schema_exists(storage)? {
    println!("Created log schema.");
    create_log_schema(storage)?;
  }

  Ok(())
}

pub(crate) fn ensure_item_schema(storage: &Connection) -> StorageResult<()> {
  if !item_schema_exists(storage)? {
    create_item_schema(storage)?;
  }

  Ok(())
}

pub(crate) fn shop_items(tx: &Transaction, within: i64) -> StorageResult<Vec<StoredItem>> {
  let query = "
    SELECT id, name, expiry, category, amount, unit
    FROM item
    WHERE date(expiry) <= date('now', ?1 || 'days')
    OR amount < CASE
      WHEN unit IN ('g', 'mL') THEN ?2
      ELSE ?3
    END
    ORDER BY date(expiry), amount;
";

  let mut stmt = tx.prepare(query)?;

  let rows: Vec<StoredItem> = stmt
    .query_map([within, LOW_STOCK_VOLUME, LOW_STOCK_PIECES], |row| {
      StoredItem::try_from(row)
    })?
    .collect::<Result<_, _>>()?;

  Ok(rows)
}

pub(crate) fn expired_items(tx: &Transaction, within: i64) -> StorageResult<Vec<StoredItem>> {
  let query = "
    SELECT id, name, expiry, category, amount, unit
    FROM item
    WHERE date(expiry) <= date('now', ?1 || ' days')
    ORDER BY date(expiry);";

  let mut stmt = tx.prepare(query)?;

  let rows: Vec<StoredItem> = stmt
    .query_map([within], |row| StoredItem::try_from(row))?
    .collect::<Result<_, _>>()?;

  Ok(rows)
}

pub(crate) fn query_item_by_id(tx: &Transaction, id: i64) -> StorageResult<Option<StoredItem>> {
  let query = "
  SELECT id, name, expiry, category, amount, unit
  FROM item
  WHERE id = ?1
";

  let mut stmt = tx.prepare(query)?;

  let item: Option<StoredItem> = stmt
    .query_row([id], |row| Ok(StoredItem::try_from(row)?))
    .optional()?;

  Ok(item)
}

pub(crate) fn list_events(tx: &Transaction) -> StorageResult<Vec<Event>> {
  let query = "
    SELECT id, ts, action, item, amount, unit, expiry
    FROM event
    ORDER BY id DESC;";

  let mut stmt = tx.prepare(query)?;

  let rows: Vec<Event> = stmt
    .query_map([], |row| Event::try_from(row))?
    .collect::<Result<_, _>>()?;

  Ok(rows)
}

pub(crate) fn get_event(tx: &Transaction, name: String) -> StorageResult<Event> {
  let query = "
  SELECT action, item, amount, unit, expiry
  FROM event
  ORDER BY id DESC;";

  let mut stmt = tx.prepare(query)?;

  let row: Event = stmt.query_row([], |row| Event::try_from(row))?;

  Ok(row)
}

pub(crate) fn searched_items(
  tx: &Transaction,
  name: String,
  category: Option<String>,
) -> StorageResult<Vec<StoredItem>> {
  let query = "
    SELECT id, name, expiry, category, amount, unit
    FROM item
    WHERE name LIKE '%' || ?1 || '%'
    AND (?2 IS NULL OR category = ?2)
    ORDER BY expiry;";

  let mut stmt = tx.prepare(query)?;

  let rows: Vec<StoredItem> = stmt
    .query_map((name, category), |row| Ok(StoredItem::try_from(row)?))?
    .collect::<Result<_, _>>()?;

  Ok(rows)
}

pub(crate) fn add_item(storage: &Connection, item: &Item) -> StorageResult<()> {
  let add_item = "
    INSERT INTO item (name, expiry, category, amount, unit)
    VALUES(?1, ?2, ?3, ?4, ?5)
    ON CONFLICT (name, expiry, category, unit)
    DO UPDATE SET amount = amount + ?4
";

  storage.execute(
    add_item,
    (
      item.name.as_str(),
      item.expiry.as_str(),
      item.category.as_str(),
      item.capacity.amount,
      item.capacity.unit.to_string(),
    ),
  )?;

  Ok(())
}

fn create_item_schema(storage: &Connection) -> StorageResult<()> {
  let schema = "
  CREATE TABLE item (
     id       INTEGER PRIMARY KEY,
     name     TEXT NOT NULL,
     expiry   TEXT NOT NULL,
     category TEXT NOT NULL,
     amount   INTEGER NOT NULL CHECK (amount >= 0),
     unit     TEXT NOT NULL,
     UNIQUE(name, expiry, category, unit)
   ) STRICT;
";

  storage.execute(schema, ())?;

  Ok(())
}

fn create_log_schema(storage: &Connection) -> StorageResult<()> {
  let schema = "
  CREATE TABLE event (
    id INTEGER PRIMARY KEY,
    ts TEXT NOT NULL,
    action TEXT NOT NULL,
    item TEXT NOT NULL,
    amount INTEGER NOT NULL,
    unit TEXT NOT NULL,
    expiry TEXT NOT NULL
  ) STRICT;
";

  storage.execute(schema, ())?;

  Ok(())
}

pub(crate) fn insert_log(
  tx: &Transaction,
  action: &str,
  item: &str,
  amount: i64,
  unit: &str,
  expiry: &str,
) -> StorageResult<()> {
  let timestamp = chrono::offset::Local::now().to_string();

  insert_log_at(tx, &timestamp, action, item, amount, unit, expiry)
}

/// Log an event with a given timestamp text. Same format as `insert_log`.
pub(crate) fn insert_log_at(
  tx: &Transaction,
  ts: &str,
  action: &str,
  item: &str,
  amount: i64,
  unit: &str,
  expiry: &str,
) -> StorageResult<()> {
  let query = "
  INSERT INTO event (ts, action, item, amount, unit, expiry)
  VALUES(?1, ?2, ?3, ?4, ?5, ?6)
";

  tx.execute(query, (ts, action, item, amount, unit, expiry))?;

  Ok(())
}

fn item_schema_exists(storage: &Connection) -> StorageResult<bool> {
  let check = "
  SELECT 1 FROM sqlite_schema WHERE type='table' AND name = ?1;
  ";

  let mut stmt = storage.prepare(check)?;
  let exists = stmt.exists(["item"])?;

  Ok(exists)
}

fn log_schema_exists(storage: &Connection) -> StorageResult<bool> {
  let check = "
  SELECT 1 FROM sqlite_schema WHERE type='table' AND name = ?1";

  let mut stmt = storage.prepare(check)?;
  let exists = stmt.exists(["event"])?;

  Ok(exists)
}
