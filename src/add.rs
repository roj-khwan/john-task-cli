// How it will work
// Create task
// // COmplied shit up idc like get all data by asking
// Send to main
// Saved to SQLite
// Display progress
use crate::task;

use inquire::{Confirm, Select, Text};

pub fn CreateTask(name_arg: Option<String>, force: bool) {
    println!("--- Adding a New Task ---");

    // On no name_arg -> Ask
    let task_name = match name_arg {
        Some(n) => n,
        None => Text::new("What is the name of the task?")
            .with_placeholder("e.g. Finish Rust Homework")
            .prompt()
            .unwrap_or_else(|_| String::from("Untitled Task")),
    };

    // Drop down type
    let categories = vec!["Work", "Hobby", "Game"];
    let category = Select::new("Which cycle category does this fit into?", categories)
        .prompt()
        .unwrap_or("Work");

    // 3. Interrogate them with a Yes/No prompt
    let is_urgent = Confirm::new("Is this task urgent?")
        .with_default(false)
        .prompt()
        .unwrap_or(false);

    // Now you have all the data!
    println!("\n Task Created Successfully!");
    println!("Name: {}", task_name);
    println!("Category: {}", category);
    println!("Urgent: {}", is_urgent);
    println!("Force Mode: {}", force);
}
