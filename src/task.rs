// Task - ID - Name
// - Desc.
// - Type (Serious/Hobby/Game)
// - Due date (none if Game)
// - Priority
// - Parent Task ID
// - Create Datatime
// - Session Start
// - Session End
use rusqlite::types::{ToSql, ToSqlOutput, ValueRef, FromSql, FromSqlResult, FromSqlError};
use chrono::{DateTime, Local};
use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum TaskCate {
    Serious, 
    Hobby, 
    Game
}
#[derive(Clone)]
pub struct Task {
    pub id:             String,
    pub name:           String,
    pub desc:           String,
    pub category:       TaskCate,
    pub create_date:    DateTime<Local>,
    pub priority:       bool,
    pub parent_id:      Option<String>,
    pub due_date:       Option<DateTime<Local>>,
    pub session_start:  Option<DateTime<Local>>,
    pub session_end:    Option<DateTime<Local>>,
}

impl fmt::Display for TaskCate {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = format!("{:?}", self);
        f.pad(&s)
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ID: {}\n", self.id)?;
        write!(f, "Name: {}\n", self.name)?;
        write!(f, "Description: {}\n", self.desc)?;
        write!(f, "Category: {}\n", self.category)?;
        write!(f, "Priority: {}\n", if self.priority {"Yes"} else {"No"})?;
        // writeln!(f, "Parent:") //Add parent later
        if self.category == TaskCate::Serious {
            write!(f, "Due: {}\n", self.due_date.unwrap())?;
        }
        write!(f, "-------------------------")
    }
}

impl ToSql for TaskCate {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        let val = match self {
            TaskCate::Serious => "Serious",
            TaskCate::Hobby => "Hobby",
            TaskCate::Game => "Game",
        };
        Ok(ToSqlOutput::from(val))
    }
}
impl FromSql for TaskCate {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "Serious" => Ok(TaskCate::Serious),
            "Hobby" => Ok(TaskCate::Hobby),
            "Game" => Ok(TaskCate::Game),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

pub struct TaskMenu<'a>(pub &'a Task);

impl<'a> fmt::Display for TaskMenu<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let cate_tag = format!("[{}]", self.0.category);
        let desc = if self.0.desc.trim().is_empty() {"***"} else {&self.0.desc};
        write!(f, "{:10} {:16} {}", cate_tag, self.0.name, desc)
    }
}
