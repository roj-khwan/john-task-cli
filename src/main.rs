mod add;
mod task;

use clap::{Parser, Subcommand};

// 1. This is the main structure for your entire CLI app
#[derive(Parser, Debug)]
#[command(name = "john-college-task cli", author, version, about = "task schedule per cycle with structure of `Work -> Hobby -> Game`.
")]
struct Cli {
    // The magic happens here: we tell clap that the command has subcommands
    #[command(subcommand)]
    command: Commands,

    // You can still have global flags here if you want (like a global --verbose)
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Add new task
    #[command(alias="a")]
    Add {
        name: String,

        /// force add no matter if there is already task
        #[arg(short, long)]
        force: bool,
    },
    /// Remove task
    #[command(alias="r")]
    Remove {
        task_id: i32,
    },
    /// Complete task
    #[command(alias="c")]
    Complete {
        task_id: i32,
    },
    /// Fetch task
    #[command(alias="f")]
    Fetch,
}

fn main() {
    let args = Cli::parse();

    if args.verbose {
        println!("Verbose mode on!!! hehe.")
    }

    match args.command {
        Commands::Add {name, force} => {
            add::CreateTask(Some(name), force);
        },
        Commands::Remove {task_id} => print!("removing"),
        Commands::Complete {task_id} => print!("Completing"),
        Commands::Fetch => print!("Fetchiing"),
    }
}
