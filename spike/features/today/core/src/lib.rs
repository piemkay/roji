//! Today: open tasks in a trivial order. Pure.
use domain::{Change, FieldValue, Task, TaskId};
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type", content = "content")]
pub enum Command {
    Done { id: TaskId },
    Rename { id: TaskId, title: String },
}

pub fn handle(cmd: Command) -> Result<Vec<Change>, String> {
    Ok(match cmd {
        Command::Done { id } => vec![Change { task: id, set: FieldValue::Done(true) }],
        Command::Rename { id, title } => vec![Change { task: id, set: FieldValue::Title(title) }],
    })
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TodayView {
    pub items: Vec<Task>,
}

/// Newest first; done tasks leave the list.
pub fn view(tasks: &[Task]) -> TodayView {
    let mut items: Vec<Task> = tasks.iter().filter(|t| !t.done && !t.title.is_empty()).cloned().collect();
    items.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then(a.id.cmp(&b.id)));
    TodayView { items }
}
