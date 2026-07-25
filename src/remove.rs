// Remove task
// Have tabs shit
use crate::task;
use inquire::{Select, Confirm};

pub fn remove_task(
    tasks: Vec<task::Task>
) -> Option<task::Task> {

    //Parse Task to format
    let tasks_fmt: Vec<task::TaskMenu> = tasks
        .iter()
        .map(|t| task::TaskMenu(t))
        .collect();

    let del_task = Select::new("Which tasks do you wanna delete?", tasks_fmt)
        .prompt()
        .unwrap()
        .0;

    // Check comfirmation
    println!("{}", del_task.clone());
    let confirm = Confirm::new("Are you sure you trying to delete this Task?")
        .with_default(true)
        .prompt()
        .unwrap_or(true);

    if confirm {
        Some(del_task.clone())
    } else {
        None
    }
}
