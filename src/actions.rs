use std::error::Error;

use clap::{Args, Subcommand};
use serde_json::*;

#[derive(Subcommand)]
pub enum Action {
  Add(AddArgs),
  Consume(ConsumeArgs),
  Update(UpdateArgs),
  Search(SearchArgs),
  Expire(ExpireArgs),
  Stats(StatsArgs),
  List(ListArgs),
}

#[derive(Args, Debug)]
pub struct AddArgs {
  name: String,
  #[arg(short = 'e', long)]
  expiry: Option<String>,
  #[arg(short = 'q', long)]
  quantity: Option<u32>,
  #[arg(short = 'u', long)]
  unit: Option<String>,
  #[arg(short = 'c', long)]
  category: Option<String>,
}

#[derive(Args, Debug)]
pub struct ConsumeArgs {
  name: String,
  #[arg(short = 'a', long)]
  amount: Option<u32>,
}

#[derive(Args, Debug)]
pub struct UpdateArgs {
  name: String,
  #[arg(short = 'a', long)]
  inc: bool,
  #[arg(short = 'd', long)]
  amount: Option<u32>,
  #[arg(short = 'e', long)]
  expiry: Option<String>,
  #[arg(short = 'u', long)]
  unit: Option<String>,
  #[arg(short = 'c', long)]
  category: Option<String>,
}

#[derive(Args, Debug)]
pub struct SearchArgs {
  name: String,
  #[arg(short = 'j', long)]
  json: Option<bool>,
}

#[derive(Args, Debug)]
pub struct ExpireArgs {
  #[arg(short = 'w', long)]
  within: Option<u32>,
  #[arg(short = 'j', long)]
  json: Option<bool>,
}

#[derive(Args, Debug)]
pub struct StatsArgs {
  #[arg(short = 'j', long)]
  json: Option<bool>,
}

#[derive(Args, Debug)]
pub struct ListArgs {
  #[arg(short = 'c', long)]
  category: String,
  #[arg(short = 'w', long)]
  within: Option<u32>,
  #[arg(short = 'e', long)]
  expired: Option<bool>,
  #[arg(short = 'j', long)]
  json: Option<bool>,
}

struct Item {
  name: String,
  expiry: String,
  quantity: u32,
  unit: String,
  category: String,
}

impl Item {
  pub fn new() -> Self {
    Self {
      name: String::new(),
      expiry: String::new(),
      quantity: 0,
      unit: String::new(),
      category: String::new(),
    }
  }
}

pub fn add_action(args: AddArgs) -> Result<()> {
  let mut new_item = Item::new();

  new_item.name = args.name;
  new_item.expiry = args.expiry.expect("There wasn't an expiry data given");
  new_item.quantity = args.quantity.expect("There wasn't a quantity given");
  new_item.unit = args.unit.expect("There wasn't a unit given");
  new_item.category = args.category.expect("There wasn't a category given");

  Ok(())
}
