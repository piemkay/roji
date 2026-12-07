//! Capture: a title goes in, a Task comes out. Pure.
use domain::{Change, FieldValue, TaskId};
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type", content = "content")]
pub enum Command {
    /// `id` is made by the client so a retried capture is not a duplicate.
    Capture { id: TaskId, title: String },
}

pub fn handle(cmd: Command) -> Result<Vec<Change>, String> {
    match cmd {
        Command::Capture { id, title } => {
            let title = title.trim().to_string();
            if title.is_empty() {
                return Err("empty title".into());
            }
            Ok(vec![Change { task: id, set: FieldValue::Title(title) }])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trims_the_title() {
        let ch = handle(Command::Capture { id: "a".into(), title: "  buy milk ".into() }).unwrap();
        assert_eq!(ch[0].set, FieldValue::Title("buy milk".into()));
    }
    #[test]
    fn refuses_an_empty_title() {
        assert!(handle(Command::Capture { id: "a".into(), title: "  ".into() }).is_err());
    }
}
