use crate::actions::Action;
use clap::Parser;

#[derive(Parser)]
#[command(name = "ripe")]
pub struct Cli {
  #[command(subcommand)]
  action: Option<Action>,
}
