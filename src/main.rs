mod actions;
mod cli;
mod config;

use actions::*;
use clap::Parser;
use cli::Cli;
use config::Config;
use std::path::PathBuf;

fn main() {
  let cli = Cli::parse();

  let mut conf: Config = Config::new();

  conf
    .load(&PathBuf::from(".").join("src").join("config.json"))
    .unwrap();

  conf
    .save(&PathBuf::from(".").join("src").join("config.json"))
    .unwrap();

  println!("Conf is: {:?}", conf);

  match cli.action {
    Some(action) => match action {
      Action::Add(add_args) => println!("Add action: {:?}", add_args),
      Action::Consume(consume_args) => println!("Consume action: {:?}", consume_args),
      Action::Update(update_args) => println!("Update action: {:?}", update_args),
      Action::Search(search_args) => println!("Search action: {:?}", search_args),
      Action::Expire(expire_args) => println!("Expire action: {:?}", expire_args),
      Action::Stats(stats_args) => println!("Stats action: {:?}", stats_args),
      Action::List(list_args) => println!("List action: {:?}", list_args),
    },

    None => {
      println!("No action specified.");
    }
  }
}

fn add_action(args: AddArgs) {}
