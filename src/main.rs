use clap::{Parser, Subcommand};

use crate::cmds::*;

mod cmds;
mod task;
mod utils;

type Result<T> = std::result::Result<T, String>;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    /// Initialize a new tasks directory
    Init(InitArgs),

    /// Add a new task to the repository
    ///
    /// Will find a task folder from cwd and go up each time it doesn't find one.
    New(NewArgs),

    /// List tasks
    Ls(LsArgs),

    /// Status and tag statistic tasks
    Summary(SummaryArgs),

    /// Eh dont worry about it
    #[command(hide = true)]
    Meow,
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init(args) => cmds::init(args),

        Commands::New(args) => cmds::new(args),

        Commands::Ls(args) => cmds::ls(args),

        Commands::Summary(args) => cmds::summary(args),

        Commands::Meow => {
            println!("mrawww!");
            Ok(())
        }
    };

    // Just using `?` above would not print the error messages nicely.
    if let Err(err) = result {
        eprintln!("Error: {}", err);
        std::process::exit(1);
    }
}
