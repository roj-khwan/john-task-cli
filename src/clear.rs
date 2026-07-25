use inquire::{Confirm};

pub fn clear_tasks_confirmation (
    force: bool
) -> bool {
    let confirm: bool;
    if force {
        confirm = true;
    } else {
        confirm = Confirm::new("Are you really trying to delete the whole thing?")
            .with_default(false)
            .prompt()
            .unwrap_or(false);
    }

    confirm
} 
