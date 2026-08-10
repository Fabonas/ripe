mod actions;
use actions::Action;
use clap::Parser;

#[derive(Parser)]
#[command(name = "ripe")]
struct Cli {
  #[command(subcommand)]
  action: Option<Action>,
}

fn main() {
  let cli = Cli::parse();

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
