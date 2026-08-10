use clap::{Args, Subcommand};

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
  #[arg(short = 'n', long)]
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
  #[arg(short = 'n', long)]
  name: String,
  #[arg(short = 'a', long)]
  amount: Option<u32>,
}

#[derive(Args, Debug)]
pub struct UpdateArgs {
  #[arg(short = 'n', long)]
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
  #[arg(short = 'n', long)]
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
