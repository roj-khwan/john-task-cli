// Task - ID - Name
// - Desc.
// - Type (Study/Hobby/Game)
// - Due date (none if Game)
// - Priority
// - Parent Task ID
// - Create Datatime
// - Session Start
// - Session End
use rusqlite::types::{ToSql, ToSqlOutput, ValueRef, FromSql, FromSqlResult, FromSqlError};
use chrono::{DateTime, Utc};
use std::fmt;

#[derive(Debug)]
pub enum TaskCate {
    Study, 
    Hobby, 
    Game
}
pub struct Task {
    pub id:             String,
    pub name:           String,
    pub desc:           String,
    pub category:       TaskCate,
    pub create_date:    DateTime<Utc>,
    pub priority:       bool,
    pub parent_id:      Option<String>,
    pub due_date:       DateTime<Utc>,
    pub session_start:  Option<DateTime<Utc>>,
    pub session_end:    Option<DateTime<Utc>>,
}

impl fmt::Display for TaskCate {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl ToSql for TaskCate {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        let val = match self {
            TaskCate::Study => "Study",
            TaskCate::Hobby => "Hobby",
            TaskCate::Game => "Game",
        };
        Ok(ToSqlOutput::from(val))
    }
}
impl FromSql for TaskCate {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "Study" => Ok(TaskCate::Study),
            "Hobby" => Ok(TaskCate::Hobby),
            "Game" => Ok(TaskCate::Game),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}
