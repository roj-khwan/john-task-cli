use directories::ProjectDirs;
use rusqlite::{params, Connection, Result};
use std::fs;
use std::path::PathBuf;
use crate::task;

fn get_db_path() -> PathBuf {
    let proj_dirs = ProjectDirs::from("io", "manhattan-femboy", "john_task_cli")
        .expect("Could not find system data directory");
    
    let data_dir = proj_dirs.data_dir();
    fs::create_dir_all(data_dir).expect("Failed to create data directory");
    
    data_dir.join("tasks.db")
}

pub fn init_db() -> Result<Connection> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path)?;

    //Incase not exist
    conn.execute(
        "CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            desc TEXT,
            category TEXT,
            create_date TEXT NOT NULL,
            priority INTEGER NOT NULL,
            parent_id TEXT,
            due_date TEXT,
            session_start TEXT,
            session_end TEXT
        )",
        [],
    )?;

    Ok(conn)
}

pub fn sql_insert_task (
    conn: &Connection,
    task: task::Task
) -> Result<usize, rusqlite::Error> {
    //sql insert
    let row_insert = conn.execute(
        "INSERT INTO tasks (id, name, desc, category, create_date, priority, parent_id, due_date, session_start, session_end)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            task.id,
            task.name,
            task.desc,
            task.category,
            task.create_date,
            task.priority as i32, // Convert bool to INTEGER for SQLite
            task.parent_id,
            task.due_date,
            task.session_start,
            task.session_end
        ],
    )?;

    Ok(row_insert)
}

pub fn sql_fetch_task (
    conn: &Connection,
) -> Result<Vec<task::Task>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT id, name, desc, category, create_date, priority, parent_id, due_date, session_start, session_end FROM tasks")?;
    let task_iter = stmt.query_map([], |row| {
        Ok(task::Task {
            id: row.get(0)?,            
            name: row.get(1)?,            
            desc: row.get(2)?,            
            category: row.get(3)?,            
            create_date: row.get(4)?,            
            priority: row.get(5)?,            
            parent_id: row.get(6)?,            
            due_date: row.get(7)?,            
            session_start: row.get(8)?,            
            session_end: row.get(9)?,            
        })
    })?;
    
    let mut tasks = Vec::new();
    for task in task_iter {
        let task = task?;
        tasks.push(task);
    }

    Ok(tasks)
}

pub fn sql_remove_task (
    conn: &Connection,
    id: String
) -> Result<usize, rusqlite::Error> {
    let row_del = conn.execute(
        "DELETE FROM tasks
        WHERE id = ?1",
        params![
            id,
        ]
    )?;

    Ok(row_del) 
}
