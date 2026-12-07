//! The Task and its fields, declared once. Data only.
use serde::{Deserialize, Serialize};
use typeshare::typeshare;

pub type TaskId = String;

/// Hybrid logical clock. Ordering (ms, counter, node) is total.
#[typeshare]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Hlc {
    #[typeshare(serialized_as = "number")]
    pub ms: u64,
    pub counter: u32,
    #[typeshare(serialized_as = "number")]
    pub node: u64,
}

impl Hlc {
    pub fn id(&self) -> String {
        format!("{:016x}-{:013}-{:08}", self.node, self.ms, self.counter)
    }
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    Hand,
    Engine,
    Agent,
}

impl Origin {
    /// Hand-set beats engine and agent whatever its time.
    pub fn rank(self) -> u8 {
        match self {
            Origin::Hand => 1,
            Origin::Engine | Origin::Agent => 0,
        }
    }
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Title,
    Done,
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "field", content = "value")]
pub enum FieldValue {
    Title(String),
    Done(bool),
}

impl FieldValue {
    pub fn field(&self) -> Field {
        match self {
            FieldValue::Title(_) => Field::Title,
            FieldValue::Done(_) => Field::Done,
        }
    }
}

/// What a feature core returns. There is no delete.
#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub task: TaskId,
    pub set: FieldValue,
}

/// A change stamped by the host: the unit of sync.
#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Op {
    pub task: TaskId,
    pub set: FieldValue,
    pub origin: Origin,
    pub hlc: Hlc,
}

impl Op {
    pub fn id(&self) -> String {
        self.hlc.id()
    }
    /// The merge key: hand first, then time.
    pub fn key(&self) -> (u8, Hlc) {
        (self.origin.rank(), self.hlc)
    }
}

/// A task as the views see it.
#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub done: bool,
    /// Time of the first op seen for this task.
    #[typeshare(serialized_as = "number")]
    pub created_ms: u64,
}
