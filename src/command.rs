use std::str::FromStr;

use chrono::NaiveDate;

use crate::date_parsing::parse_date;
use crate::error::{InputError, InputResult};
use crate::item::Unit;

#[derive(Debug)]
pub enum Command {
  Add {
    name: String,
    expiry: NaiveDate,
    quantity: i64,
    unit: Unit,
    category: String,
  },
  Shop {
    within: i64,
  },
  Consume {
    id: i64,
    amount: i64,
  },
  Expiry {
    within: i64,
  },
  Search {
    name: String,
    category: Option<String>,
    json: bool,
  },
  List {
    within: Option<i64>,
  },
  Seed {
    count: u32,
  },
  Repeat {
    name: String,
    date: NaiveDate,
  },
  Help {
    command: Option<String>,
  },
  ListEvents,
  Exit,
  DelDatabase,
}

impl FromStr for Command {
  type Err = InputError;

  fn from_str(line: &str) -> Result<Self, Self::Err> {
    let line = line.trim();

    if line.is_empty() {
      return Err(InputError::NoCommand);
    }

    let args: Vec<&str> = line.split_whitespace().collect();

    let command = match Command::parse(&args) {
      Ok(cmd) => cmd,
      Err(e) => {
        return Err(e);
      }
    };

    Ok(command)
  }
}

impl Command {
  pub fn parse(args: &[&str]) -> InputResult<Self> {
    match arg(args, 0)?.to_lowercase().as_str() {
      "add" => parse_add(args),
      "shop" => parse_shop(args),
      "consume" => parse_consume(args),
      "list" => parse_list(args),
      "seed" => parse_seed(args),
      "search" => parse_search(args),
      "help" => parse_help(args),
      "expiry" => parse_expiry(args),
      "repeat" => parse_repeat(args),
      "exit" => Ok(Command::Exit),
      "list_events" => Ok(Command::ListEvents),
      "delete_database" => Ok(Command::DelDatabase),
      other => Err(InputError::InvalidCommand(other.to_string())),
    }
  }
}

fn arg<'a>(args: &'a [&str], i: usize) -> InputResult<&'a str> {
  args
    .get(i)
    .copied()
    .ok_or(InputError::MissingArgument(i + 1))
}

fn parse_expiry(args: &[&str]) -> InputResult<Command> {
  Ok(Command::Expiry {
    within: arg(args, 1)?.parse::<i64>()?,
  })
}

fn parse_repeat(args: &[&str]) -> InputResult<Command> {
  Ok(Command::Repeat {
    name: arg(args, 1)?.to_string(),
    date: parse_date(arg(args, 2)?.to_string().as_str())?,
  })
}

fn parse_shop(args: &[&str]) -> InputResult<Command> {
  Ok(Command::Shop {
    within: arg(args, 1)?.parse::<i64>()?,
  })
}

fn parse_add(args: &[&str]) -> InputResult<Command> {
  let name = arg(args, 1)?.to_string();
  let expiry = arg(args, 2)?;
  let quantity = arg(args, 3)?.parse::<i64>()?;
  let unit = arg(args, 4)?;
  let category = arg(args, 5)?.to_string();

  let expiry = parse_date(expiry)?;

  if quantity <= 0 {
    return Err(InputError::InvalidAmount);
  }

  let (quantity, unit) = Unit::parse(unit, quantity);

  Ok(Command::Add {
    name,
    quantity,
    expiry,
    unit,
    category,
  })
}

fn parse_consume(args: &[&str]) -> InputResult<Command> {
  let id: i64 = arg(args, 1)?.parse::<i64>()?;
  let amount = arg(args, 2)?.parse::<i64>()?;

  if amount <= 0 {
    return Err(InputError::InvalidAmount);
  }

  Ok(Command::Consume { id, amount })
}

fn parse_list(args: &[&str]) -> InputResult<Command> {
  let mut within: Option<i64> = None;

  let mut i = 1;

  while i < args.len() {
    match arg(args, i)? {
      "-w" => {
        within = Some(arg(args, i + 1)?.parse::<i64>()?);
        i += 2;
      }

      other => return Err(InputError::InvalidAttribute(other.to_string())),
    }
  }

  Ok(Command::List { within })
}

fn parse_seed(args: &[&str]) -> InputResult<Command> {
  let count = arg(args, 1)?.parse::<u32>()?;

  Ok(Command::Seed { count })
}

fn parse_search(args: &[&str]) -> InputResult<Command> {
  let name = arg(args, 1)?.to_string();
  let mut category: Option<String> = None;
  let mut json: bool = false;

  let mut i = 2;

  while i < args.len() {
    match arg(args, i)? {
      "-c" => {
        if category.is_some() {
          return Err(InputError::AttributeSet("-c".to_string()));
        }

        category = Some(arg(args, i + 1)?.to_string());
        i += 2;
      }
      "-j" => {
        if json {
          return Err(InputError::AttributeSet("-j".to_string()));
        }

        json = true;
        i += 1;
      }
      other => return Err(InputError::InvalidAttribute(other.to_string())),
    }
  }

  Ok(Command::Search {
    name,
    category,
    json,
  })
}

fn parse_help(args: &[&str]) -> InputResult<Command> {
  if args.len() > 1 {
    Ok(Command::Help {
      command: Some(arg(args, 1)?.to_string()),
    })
  } else {
    Ok(Command::Help { command: None })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  // --- Command::add ---

  #[test]
  fn parses_add_with_all_arguments() {
    // `Unit::parse` rescales litres to millilitres, so 1 l is 1000 mL.
    let args = ["add", "milk", "2026-01-15", "1", "l", "dairy"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::Add {
        name,
        expiry,
        quantity,
        unit,
        category,
      } => {
        assert_eq!(name, "milk");
        assert_eq!(expiry, NaiveDate::from_ymd_opt(2026, 1, 15).unwrap());
        assert_eq!(quantity, 1000);
        assert_eq!(unit.to_string(), "mL");
        assert_eq!(category, "dairy");
      }
      _ => panic!("expected the add command"),
    }
  }

  #[test]
  fn parses_add_and_rescales_kilograms_to_grams() {
    let args = ["add", "flour", "2026-02-01", "2", "kg", "bakery"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::Add { quantity, unit, .. } => {
        assert_eq!(quantity, 2000);
        assert_eq!(unit.to_string(), "g");
      }
      _ => panic!("expected the add command"),
    }
  }

  #[test]
  fn parses_add_with_a_count_unit_and_no_rescaling() {
    let args = ["add", "eggs", "2026-03-01", "12", "tray", "dairy"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::Add { quantity, unit, .. } => {
        assert_eq!(quantity, 12);
        assert_eq!(unit.to_string(), "tray");
      }
      _ => panic!("expected the add command"),
    }
  }

  #[test]
  fn keeps_the_argument_case_of_add() {
    // Only the command name is lowercased. The unit is, but the name and the category are not.
    let args = ["ADD", "Milk", "2026-01-15", "1", "L", "Dairy"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::Add {
        name,
        unit,
        category,
        ..
      } => {
        assert_eq!(name, "Milk");
        assert_eq!(unit.to_string(), "mL");
        assert_eq!(category, "Dairy");
      }
      _ => panic!("expected the add command"),
    }
  }

  #[test]
  fn rejects_add_with_a_missing_category() {
    // The category is missing. The error reports position 6.
    let args = ["add", "milk", "2026-01-15", "1", "l"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::MissingArgument(6))));
  }

  #[test]
  fn rejects_add_with_a_missing_unit() {
    let args = ["add", "milk", "2026-01-15", "1"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::MissingArgument(5))));
  }

  #[test]
  fn rejects_add_with_a_non_numeric_quantity() {
    let args = ["add", "milk", "2026-01-15", "one", "l", "dairy"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::ParseInt(_))));
  }

  #[test]
  fn rejects_add_with_a_negative_quantity() {
    // The parser owns the check now. `run_add` no longer sees a negative amount.
    let args = ["add", "milk", "2026-01-15", "-1", "l", "dairy"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidAmount)));
  }

  #[test]
  fn rejects_add_with_a_zero_quantity() {
    let args = ["add", "milk", "2026-01-15", "0", "l", "dairy"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidAmount)));
  }

  #[test]
  fn rejects_add_with_an_invalid_date() {
    let args = ["add", "milk", "2026-13-45", "1", "l", "dairy"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidDate(_))));
  }

  #[test]
  fn parses_the_add_quantity_before_the_expiry() {
    // The quantity is read first, so a bad quantity wins over a bad date.
    let args = ["add", "milk", "not-a-date", "abc", "l", "dairy"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::ParseInt(_))));
  }

  // --- Command::consume ---

  #[test]
  fn parses_consume_with_all_arguments() {
    let args = ["consume", "3", "500"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::Consume { id, amount } => {
        assert_eq!(id, 3);
        assert_eq!(amount, 500);
      }
      _ => panic!("expected the consume command"),
    }
  }

  #[test]
  fn rejects_consume_without_an_amount() {
    let args = ["consume", "3"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::MissingArgument(3))));
  }

  #[test]
  fn rejects_consume_with_a_non_numeric_id() {
    let args = ["consume", "abc", "500"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::ParseInt(_))));
  }

  #[test]
  fn rejects_consume_with_a_non_numeric_amount() {
    let args = ["consume", "3", "many"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::ParseInt(_))));
  }

  #[test]
  fn rejects_consume_with_a_zero_amount() {
    let args = ["consume", "3", "0"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidAmount)));
  }

  #[test]
  fn rejects_consume_with_a_negative_amount() {
    let args = ["consume", "3", "-1"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidAmount)));
  }

  #[test]
  fn parses_the_consume_amount_before_the_id() {
    // The amount check runs first, so a zero amount wins over a bad id.
    let args = ["consume", "abc", "0"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidAmount)));
  }

  // --- Command::shop ---

  #[test]
  fn parses_shop_with_a_within_value() {
    let command = Command::parse(&["shop", "7"]).unwrap();

    match command {
      Command::Shop { within } => assert_eq!(within, 7),
      _ => panic!("expected the shop command"),
    }
  }

  #[test]
  fn rejects_shop_without_a_within_value() {
    let result = Command::parse(&["shop"]);

    assert!(matches!(result, Err(InputError::MissingArgument(2))));
  }

  #[test]
  fn rejects_shop_with_a_non_numeric_within_value() {
    let result = Command::parse(&["shop", "soon"]);

    assert!(matches!(result, Err(InputError::ParseInt(_))));
  }

  // --- Command::expiry ---

  #[test]
  fn parses_expiry_with_a_within_value() {
    let command = Command::parse(&["expiry", "30"]).unwrap();

    match command {
      Command::Expiry { within } => assert_eq!(within, 30),
      _ => panic!("expected the expiry command"),
    }
  }

  #[test]
  fn rejects_expiry_without_a_within_value() {
    let result = Command::parse(&["expiry"]);

    assert!(matches!(result, Err(InputError::MissingArgument(2))));
  }

  // --- Command::list ---

  #[test]
  fn parses_list_without_flags() {
    let args = ["list"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::List { within } => {
        assert!(within.is_none());
      }
      _ => panic!("expected the list command"),
    }
  }

  #[test]
  fn parses_list_with_a_within_value() {
    let args = ["list", "-w", "30"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::List { within } => {
        assert_eq!(within, Some(30));
      }
      _ => panic!("expected the list command"),
    }
  }

  #[test]
  fn rejects_list_with_the_removed_category_flag() {
    // The list command only accepts the -w flag.
    let args = ["list", "-c", "dairy"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidAttribute(_))));
  }

  #[test]
  fn rejects_list_with_an_unknown_flag() {
    let args = ["list", "-x", "dairy"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidAttribute(_))));
  }

  #[test]
  fn rejects_list_when_a_flag_misses_its_value() {
    let args = ["list", "-w"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::MissingArgument(_))));
  }

  #[test]
  fn rejects_list_with_a_non_numeric_within_value() {
    let args = ["list", "-w", "soon"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::ParseInt(_))));
  }

  #[test]
  fn parses_list_with_a_negative_within_value() {
    // TODO A11 will reject a negative `within`. The parser still accepts it.
    let args = ["list", "-w", "-7"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::List { within } => {
        assert_eq!(within, Some(-7));
      }
      _ => panic!("expected the list command"),
    }
  }

  // --- Command::search ---

  #[test]
  fn parses_search_with_a_name_only() {
    let args = ["search", "milk"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::Search {
        name,
        category,
        json,
      } => {
        assert_eq!(name, "milk");
        assert!(category.is_none());
        assert!(!json);
      }
      _ => panic!("expected the search command"),
    }
  }

  #[test]
  fn parses_search_with_all_flags() {
    let args = ["search", "milk", "-c", "dairy", "-j"];
    let command = Command::parse(&args).unwrap();

    match command {
      Command::Search {
        name,
        category,
        json,
      } => {
        assert_eq!(name, "milk");
        assert_eq!(category.as_deref(), Some("dairy"));
        assert!(json);
      }
      _ => panic!("expected the search command"),
    }
  }

  #[test]
  fn rejects_search_with_a_duplicate_category_flag() {
    let args = ["search", "milk", "-c", "dairy", "-c", "fruit"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::AttributeSet(_))));
  }

  #[test]
  fn rejects_search_with_a_duplicate_json_flag() {
    let args = ["search", "milk", "-j", "-j"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::AttributeSet(_))));
  }

  #[test]
  fn rejects_search_without_a_name() {
    let args = ["search"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::MissingArgument(2))));
  }

  #[test]
  fn rejects_search_with_an_unknown_flag() {
    let args = ["search", "milk", "-x"];
    let result = Command::parse(&args);

    assert!(matches!(result, Err(InputError::InvalidAttribute(_))));
  }

  // --- Command::seed ---

  #[test]
  fn parses_seed_with_a_count() {
    let command = Command::parse(&["seed", "10000"]).unwrap();

    match command {
      Command::Seed { count } => assert_eq!(count, 10000),
      _ => panic!("expected the seed command"),
    }
  }

  #[test]
  fn rejects_seed_without_a_count() {
    let result = Command::parse(&["seed"]);

    assert!(matches!(result, Err(InputError::MissingArgument(2))));
  }

  #[test]
  fn rejects_seed_with_a_negative_count() {
    // `count` is a u32, so a minus sign is not a number.
    let result = Command::parse(&["seed", "-1"]);

    assert!(matches!(result, Err(InputError::ParseInt(_))));
  }

  #[test]
  fn rejects_seed_with_a_count_above_the_u32_range() {
    let result = Command::parse(&["seed", "4294967296"]);

    assert!(matches!(result, Err(InputError::ParseInt(_))));
  }

  // --- Commands without arguments ---

  #[test]
  fn parses_exit_and_delete_database() {
    assert!(matches!(Command::parse(&["exit"]), Ok(Command::Exit)));
    assert!(matches!(
      Command::parse(&["delete_database"]),
      Ok(Command::DelDatabase)
    ));
  }

  #[test]
  fn parses_list_events() {
    assert!(matches!(
      Command::parse(&["list_events"]),
      Ok(Command::ListEvents)
    ));
  }

  #[test]
  fn parses_help_with_and_without_a_command_name() {
    let with_arg = Command::parse(&["help", "add"]).unwrap();
    let without_arg = Command::parse(&["help"]).unwrap();

    match with_arg {
      Command::Help { command } => assert_eq!(command.as_deref(), Some("add")),
      _ => panic!("expected the help command"),
    }

    match without_arg {
      Command::Help { command } => assert!(command.is_none()),
      _ => panic!("expected the help command"),
    }
  }

  #[test]
  fn keeps_the_case_of_the_help_command_name() {
    // `run_help` lowercases the name, the parser does not.
    let command = Command::parse(&["help", "ADD"]).unwrap();

    match command {
      Command::Help { command } => assert_eq!(command.as_deref(), Some("ADD")),
      _ => panic!("expected the help command"),
    }
  }

  // --- General parser behavior ---

  #[test]
  fn rejects_an_unknown_command() {
    let result = Command::parse(&["fly"]);

    assert!(matches!(result, Err(InputError::InvalidCommand(_))));
  }

  #[test]
  fn is_case_insensitive() {
    // The parser converts the command name to lowercase.
    assert!(matches!(
      Command::parse(&["LIST"]),
      Ok(Command::List { .. })
    ));
    assert!(matches!(
      Command::parse(&["List_Events"]),
      Ok(Command::ListEvents)
    ));
    assert!(matches!(Command::parse(&["EXIT"]), Ok(Command::Exit)));
  }

  // --- FromStr: one input line ---

  #[test]
  fn rejects_an_empty_line() {
    let result = "".parse::<Command>();

    assert!(matches!(result, Err(InputError::NoCommand)));
  }

  #[test]
  fn rejects_a_line_with_only_spaces() {
    let result = "   ".parse::<Command>();

    assert!(matches!(result, Err(InputError::NoCommand)));
  }

  #[test]
  fn trims_a_line_and_splits_it_on_any_whitespace() {
    let command = "  list   -w   30  ".parse::<Command>().unwrap();

    match command {
      Command::List { within } => assert_eq!(within, Some(30)),
      _ => panic!("expected the list command"),
    }
  }

  #[test]
  fn parses_a_whole_line_into_add() {
    let command = "add milk 2026-01-15 1 l dairy".parse::<Command>().unwrap();

    match command {
      Command::Add {
        name,
        expiry,
        quantity,
        unit,
        category,
      } => {
        assert_eq!(name, "milk");
        assert_eq!(expiry, NaiveDate::from_ymd_opt(2026, 1, 15).unwrap());
        assert_eq!(quantity, 1000);
        assert_eq!(unit.to_string(), "mL");
        assert_eq!(category, "dairy");
      }
      _ => panic!("expected the add command"),
    }
  }
}
