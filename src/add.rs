// How it will work
// Create task
// // COmplied shit up idc like get all data by asking
// Send to main
// Saved to SQLite
// Display progress
use crate::task;

use inquire::{Confirm, Select, Text, DateSelect};
use chrono::{Utc, NaiveTime, NaiveDateTime};
use uuid::Uuid;

pub fn create_task(name_arg: Option<String>, force: bool)
-> Result<task::Task, Box<dyn std::error::Error>> {
    println!("--- Adding a New Task ---");

    // drop down type
    use task::TaskCate;
    let categories = vec![TaskCate::Study, TaskCate::Hobby, TaskCate::Game];
    let category = Select::new("Which category is this task??", categories)
        .prompt()
        .unwrap_or(TaskCate::Study);

    let task_name = match name_arg {
        Some(n) => n,
        None => Text::new("Name or Short Desc. for this!")
            .with_placeholder("e.g. Finish Rust Homework")
            .prompt()
            .unwrap_or_else(|_| String::from("Untitled Task")),
    };

    let desc = Text::new("Can I ask the details of this task pretty please~")
        .with_placeholder("e.g. Homework of teacher John")
        .prompt()
        .unwrap_or_else(|_| String::from(""));

    let is_urgent = Confirm::new("Is this task urgent?")
        .with_default(false)
        .prompt()
        .unwrap_or(false);

    let due_date = DateSelect::new("When is it due?")
        .with_min_date(Utc::now().date_naive())
        .prompt()
        .unwrap_or(Utc::now().date_naive());

    let due_time_buffer = Text::new("Hours? Pretty please~")
        .prompt()
        .unwrap_or("00 00".to_string());
    
    let due_time = NaiveTime::parse_from_str(&due_time_buffer, "%H %M")
        .unwrap_or(NaiveTime::from_hms_opt(0, 0, 0)
            .unwrap());
    
    let due_datetime = NaiveDateTime::new(due_date, due_time).and_utc();

    let crt_datetime = Utc::now();

    let new_id = Uuid::new_v4().to_string();

    let task = task::Task {
        id: new_id,
        name: task_name,
        desc: desc,
        category: category,
        create_date: crt_datetime,  
        priority: is_urgent,
        parent_id: None, // TODO implement parent logic!
        due_date: due_datetime,
        session_start: None,
        session_end: None,
    };

    Ok(task)
}
