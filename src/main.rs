mod add;
mod remove;
mod clear;
mod task;
mod database;
mod file;

use clap::{Parser, Subcommand};

// 1. This is the main structure for your entire CLI app
#[derive(Parser, Debug)]
#[command(name = "john-college-task cli", author, version, about = "task schedule per cycle with structure of `Work -> Hobby -> Game`.")]
struct Cli {
    // The magic happens here: we tell clap that the command has subcommands
    #[command(subcommand)]
    command: Option<Commands>,

    // You can still have global flags here if you want (like a global --verbose)
    // TODO make verbose work
    #[arg(short, long, global = true)]
    verbose: bool,

    #[arg(short, long, global = true)]
    force: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Add new task
    #[command(alias="a")]
    Add {
        name: Option<String>,
    },
    /// Remove task
    #[command(alias="r")]
    Remove,
    /// Complete task
    #[command(alias="c")]
    Complete {
        task_id: i32,
    },
    #[command(alias="cl")]
    Clear,
    /// Fetch task
    #[command(alias="f")]
    Fetch,
    /// List all tasks
    #[command(alias="l")]
    List,
}

fn main() {
    let args = Cli::parse();
    let conn = database::init_db()
        .unwrap();

    if args.verbose {
        println!("Verbose mode on!!! hehe.")
    }

    match args.command {
        Some(Commands::Add {name}) => {
            // TODO make force usable
            let task = add::create_task(name, args.force)
                .unwrap();
            let sql_ret = database::sql_insert_task(&conn, task.clone());
            match sql_ret {
                Ok(ret) => {
                    println!("Yippee! Successfully add {ret} task!");
                    println!("{}", task);
                }
                Err(e) =>{
                    println!("Nya!? Something gone wrong!");
                    println!("{e}");
                }
            }
        }
        Some(Commands::Remove) => {
            // TODO make force mean something
            let tasks = database::sql_fetch_task(&conn);

            let del_task = remove::remove_task(tasks.expect("Task List Error!!!")); 

            let ret = match del_task.clone() {
                Some(t) => database::sql_remove_task(&conn, t.id).unwrap_or(0),
                None => 0,
            };

            match ret {
                0 => println!("Task remove failed"),
                _ => println!("Task remove successful!\nRemove {} tasks!", ret),
            }
        }
        Some(Commands::Complete {task_id}) => {
            // TODO make complete

        }
        Some(Commands::Clear) => {
            let confirm = clear::clear_tasks_confirmation(args.force);

            let ret = conn.execute(
                "DELETE FROM tasks", 
                ()
            ); 

            match ret.unwrap() {
                0 => println!("Clearing failed!?!"),
                x => println!("All {} lines clear!~ Hope that wasn't something important...", x),
            }
        }
        Some(Commands::Fetch) => {
            // TODO check user status
            // TODO choose task accordin to status
            // TODO 
            // if task display
            // else choose new
        }
        Some(Commands::List) => 'block: {
            let tasks = database::sql_fetch_task(&conn)
                .unwrap_or_default();

            if tasks.is_empty() {
                println!("As empty as my stomach!");
                break 'block;
            }

            for task in tasks {
                println!("{:16} {:8} {}", task.name, task.category, task.due_date.unwrap_or_default());
            }
        }
        None => {
            let task = add::create_task(None, args.force)
                .unwrap();
            let sql_ret = database::sql_insert_task(&conn, task.clone());
            match sql_ret {
                Ok(ret) => {
                    println!("Yippee! Successfully add {ret} tasks!");
                    println!("{}", task);
                }
                Err(e) =>{
                    println!("Nya!? Something gone wrong!");
                    println!("{e}");
                }
            }
        }
    }
}
