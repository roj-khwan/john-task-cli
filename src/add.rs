// How it will work
// Create task
// // COmplied shit up idc like get all data by asking
// Send to main
// Saved to SQLite
// Display progress
use crate::task;

use inquire::{Confirm, Select, Text, DateSelect, validator::Validation};
use chrono::{Local, NaiveTime, NaiveDateTime, DateTime};
use uuid::Uuid;

pub fn create_task(name_arg: Option<String>, force: bool)
-> Result<task::Task, Box<dyn std::error::Error>> {
    println!("--- Adding a New Task ---");

    let new_id = Uuid::new_v4().to_string();

    // drop down cate
    use task::TaskCate;
    let categories = vec![TaskCate::Serious, TaskCate::Hobby, TaskCate::Game];
    let category = Select::new("Which category is this task??", categories)
        .prompt()
        .unwrap_or(TaskCate::Serious);

    // Task Name cannot be empty
    let task_name = match name_arg {
        Some(n) => n,
        None => Text::new("Name or Short Desc. for this!")
            .with_placeholder("e.g. Finish Rust Homework")
            .with_validator(|input: &str| {
                if input.trim().is_empty() {
                    Ok(Validation::Invalid("Task name can't be empty, you gremlin!".into()))
                } else {
                    Ok(Validation::Valid)
                }
            })
            .prompt()
            .unwrap_or_else(|_| String::from("Untitled Task")),
    };

    let desc = Text::new("Can I ask the details of this task pretty please~")
        .with_placeholder("e.g. Homework of teacher John")
        .prompt()
        .unwrap_or_else(|_| String::from(""));

    let is_urgent: bool;
    let due_datetime: Option<DateTime<Local>>;
    let crt_datetime = Local::now();

    match category {
        task::TaskCate::Serious => {
            // Check Urgency priority
            is_urgent = Confirm::new("Is this task urgent?")
                .with_default(false)
                .prompt()
                .unwrap_or(false);

            // Do black magic to parse time
            // Parse Date from inquire interface first 
            // then parse hours and minute thru inpuire texty interface
            let due_date = DateSelect::new("When is it due?")
                .with_min_date(Local::now().date_naive())
                .prompt()?;

            let due_hour: u32 = Text::new("Hours?")
                .prompt()
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(23);

            let due_minute: u32 = Text::new("Minutes?")
                .prompt()
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(59);
            
            let due_time = NaiveTime::from_hms_opt(due_hour, due_minute, 0).unwrap_or_default();
            
            due_datetime = NaiveDateTime::new(due_date, due_time)
                .and_local_timezone(Local)
                .single();
        }
        task::TaskCate::Hobby => {
            // Check Urgency priority
            is_urgent = Confirm::new("Is this task urgent?")
                .with_default(false)
                .prompt()
                .unwrap_or(false);

            due_datetime = None;
        }
        task::TaskCate::Game => {
            is_urgent = false;
            due_datetime = None;
        }
    }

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
