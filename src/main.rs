#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigma-ggplot2", about = "SigmaOS ggplot2")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigma-ggplot2: no entries configured."),
        Commands::Status => println!("sigma-ggplot2: ready."),
    }
}
