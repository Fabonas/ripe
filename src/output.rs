use crate::{
  actions::Report,
  error::{InputError, InputResult},
  storage::{Event, StoredItem},
};

pub(crate) const COMMANDS: &[(&str, &str, &str, Option<&str>)] = &[
  (
    "add",
    "add <name> <expiry> <quantity> <unit> <category>",
    "Add an item to storage.",
    Some("add milk 2025-12-31 1 l dairy"),
  ),
  (
    "shop",
    "shop <within>",
    "Show items to buy that expire soon or run low.",
    Some("shop 7"),
  ),
  (
    "consume",
    "consume <id> <amount>",
    "Remove an amount from an item.",
    Some("consume 3 500"),
  ),
  (
    "expiry",
    "expiry <within>",
    "Show items that expire within N days.",
    Some("expiry 30"),
  ),
  (
    "search",
    "search <name> [-c <category>] [-j]",
    "Find items whose name matches.",
    Some("search milk -c dairy"),
  ),
  (
    "list",
    "list [-w <within>]",
    "List all items in storage.",
    Some("list -w 30"),
  ),
  ("list_events", "list_events", "Show the event log.", None),
  (
    "seed",
    "seed <count>",
    "Fill storage with sample products.",
    Some("seed 10000"),
  ),
  (
    "help",
    "help [<command>]",
    "Show help for a command.",
    Some("help add"),
  ),
  (
    "delete_database",
    "delete_database",
    "Delete the database and all its items.",
    None,
  ),
  ("exit", "exit", "Leave ripe.", None),
];

pub(crate) fn print_events(rows: Vec<Event>) {
  if rows.is_empty() {
    println!("No events yet.");
    return;
  }

  let action_width = rows
    .iter()
    .map(|r| r.command.len())
    .max()
    .unwrap_or(0)
    .max("ACTION".len());
  let item_width = rows
    .iter()
    .map(|r| r.item.len())
    .max()
    .unwrap_or(0)
    .max("ITEM".len());
  let amount_width = rows
    .iter()
    .map(|r| event_amount_cell(r.quantity, &r.unit).len())
    .max()
    .unwrap_or(0)
    .max("AMOUNT".len());
  let expiry_width = rows
    .iter()
    .map(|r| r.expiry.len())
    .max()
    .unwrap_or(0)
    .max("EXPIRY".len());

  println!(
    "{:<4} | {:<16} | {:<action_width$} | {:<item_width$} | {:<amount_width$} | {:<expiry_width$}",
    "ID", "WHEN", "ACTION", "ITEM", "AMOUNT", "EXPIRY"
  );

  for row in rows {
    let when = row.ts.get(..16).unwrap_or(row.ts.as_str());

    println!(
      "{:<4} | {:<16} | {:<action_width$} | {:<item_width$} | {:<amount_width$} | {:<expiry_width$}",
      row.id,
      when,
      row.command,
      row.item,
      event_amount_cell(row.quantity, &row.unit),
      row.expiry
    );
  }
}

fn event_amount_cell(amount: i64, unit: &str) -> String {
  if unit.is_empty() {
    amount.to_string()
  } else {
    format!("{amount} {unit}")
  }
}

pub(crate) fn print_stored_items(rows: Vec<StoredItem>) {
  let name_width = rows.iter().map(|row| row.name.len()).max().unwrap_or(0);
  let category_width = rows.iter().map(|row| row.category.len()).max().unwrap_or(0);

  for row in rows {
    print_stored_item(row, name_width, category_width);
  }
}

fn print_stored_item(row: StoredItem, name_width: usize, category_width: usize) {
  println!(
    "{:<6} | {:<name_width$} | {} | {:<category_width$} | {:<6} x {:<3}",
    row.id, row.name, row.expiry, row.category, row.quantity, row.unit
  );
}

pub(crate) fn command_about(name: &str) -> InputResult<String> {
  let Some((_, sig, desc, example)) = COMMANDS.iter().find(|&&(cmd, ..)| cmd == name) else {
    return Err(InputError::InvalidCommand(name.to_string()));
  };

  let mut about = String::from(*sig);
  about.push_str("\n    ");
  about.push_str(desc);

  if let Some(example) = example {
    about.push_str("\n    Example: ");
    about.push_str(example);
  }

  Ok(about)
}

pub(crate) fn print_help() -> InputResult<()> {
  println!("ripe - a fridge inventory manager");
  println!();
  println!("Commands:");
  println!();

  for command in [
    "add",
    "shop",
    "consume",
    "expiry",
    "search",
    "list",
    "seed",
    "help",
    "delete_database",
    "exit",
  ] {
    let command = command_about(&command.to_lowercase())?;
    println!("{command}");
    println!();
  }

  println!("Type 'help <command>' for details on one command.");
  Ok(())
}

pub(crate) fn render(report: Report) -> bool {
  match report {
    Report::Items(stored_items) => {
      print_stored_items(stored_items);
      true
    }
    Report::Events(events) => {
      print_events(events);
      true
    }
    Report::Message(msg) => {
      println!("{msg}");
      true
    }
    Report::Refused(msg) => {
      println!("{msg}");
      true
    }
    Report::Quit => false,
    Report::None => true,
  }
}
