// Task
// - ID
// - Name
// - Desc.
// - Type (Study/Hobby/Game)
// - Due date (none if Game)
// - Priority
// - Parent Task ID
// - Create Datatime
// - Session Start
// - Session End
use chrono::{DateTime, Utc};

pub enum TaskType {
    Study, 
    Hobby, 
    Game
}
pub struct Task {
    ID: String,
    Name: String,
    Desc: String,
    Type: TaskType,
    CreateDate: DateTime<Utc>,
    Priority: i8,
    ParentID: String,
    DueDate: DateTime<Utc>,
    SessionStart: DateTime<Utc>,
    SessionEnd: DateTime<Utc>,
}
