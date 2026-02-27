mod command;
mod commands;

use clap::{Parser, Subcommand};

use command::Command;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Jwt,
}

fn main() {
    let cli = Cli::parse();
    let exec: Box<dyn Command> = match cli.command {
        Commands::Jwt => Box::new(commands::generate_jwt_secret::JwtCommand {}),
    };

    exec.execute();
}
