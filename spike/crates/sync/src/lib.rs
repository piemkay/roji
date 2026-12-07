//! Clocks, ops, the merge order, and the one blocking Store seam.
use anyhow::Result;
use domain::{Field, FieldValue, Hlc, Op, Origin, Task};

/// The winning value of one field, with what made it win.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldState {
    pub value: FieldValue,
    pub origin: Origin,
    pub hlc: Hlc,
}

impl FieldState {
    pub fn key(&self) -> (u8, Hlc) {
        (self.origin.rank(), self.hlc)
    }
}

/// Blocking on every platform, the server included.
pub trait Store {
    fn begin(&mut self) -> Result<()>;
    fn commit(&mut self) -> Result<()>;
    /// Insert into the log. Returns false when the op is already there.
    /// `seq` is the authority's sequence number when known; the server's
    /// store assigns its own and ignores it.
    fn insert_op(&mut self, op: &Op, seq: Option<i64>) -> Result<bool>;
    /// Ops with a sequence number above `after`, in order (authority side).
    fn ops_after(&mut self, after: i64, limit: i64) -> Result<Vec<(i64, Op)>>;
    /// Ops this device made that the server has not acknowledged.
    fn unsent(&mut self) -> Result<Vec<Op>>;
    fn mark_sent(&mut self, ids: &[String]) -> Result<()>;
    fn field(&mut self, task: &str, field: Field) -> Result<Option<FieldState>>;
    fn put_field(&mut self, task: &str, st: &FieldState) -> Result<()>;
    /// Record that a task exists; its creation time is the earliest op time seen.
    fn note_task(&mut self, task: &str, ms: u64) -> Result<()>;
    fn tasks(&mut self) -> Result<Vec<Task>>;
    fn meta(&mut self, key: &str) -> Result<Option<String>>;
    fn set_meta(&mut self, key: &str, val: &str) -> Result<()>;
}

/// Apply one op: log it, and let it win its field if its key is higher.
/// Idempotent and commutative, so every replica converges.
pub fn apply(store: &mut dyn Store, op: &Op, seq: Option<i64>) -> Result<bool> {
    if !store.insert_op(op, seq)? {
        return Ok(false);
    }
    store.note_task(&op.task, op.hlc.ms)?;
    let field = op.set.field();
    let cur = store.field(&op.task, field)?;
    let incoming = FieldState { value: op.set.clone(), origin: op.origin, hlc: op.hlc };
    let wins = match &cur {
        None => true,
        Some(c) => incoming.key() > c.key(),
    };
    if wins {
        store.put_field(&op.task, &incoming)?;
    }
    Ok(wins)
}

/// HLC tick for a local event. `now` is the (possibly skewed) wall clock.
pub fn tick(last: Hlc, now: u64) -> Hlc {
    if now > last.ms {
        Hlc { ms: now, counter: 0, node: last.node }
    } else {
        Hlc { ms: last.ms, counter: last.counter + 1, node: last.node }
    }
}

/// HLC update on receiving a remote clock.
pub fn observe(last: Hlc, remote: Hlc, now: u64) -> Hlc {
    let ms = now.max(last.ms).max(remote.ms);
    let counter = if ms == last.ms && ms == remote.ms {
        last.counter.max(remote.counter) + 1
    } else if ms == last.ms {
        last.counter + 1
    } else if ms == remote.ms {
        remote.counter + 1
    } else {
        0
    };
    Hlc { ms, counter, node: last.node }
}

/// An in-memory store: the third adapter behind the seam, used by tests.
pub mod mem {
    use super::*;
    use std::collections::{BTreeMap, HashMap};

    #[derive(Default)]
    pub struct MemStore {
        log: BTreeMap<String, (Option<i64>, bool, Op)>,
        next_seq: i64,
        pub authority: bool,
        fields: HashMap<(String, Field), FieldState>,
        created: HashMap<String, u64>,
        meta: HashMap<String, String>,
    }

    impl Store for MemStore {
        fn begin(&mut self) -> Result<()> { Ok(()) }
        fn commit(&mut self) -> Result<()> { Ok(()) }
        fn insert_op(&mut self, op: &Op, seq: Option<i64>) -> Result<bool> {
            if self.log.contains_key(&op.id()) {
                return Ok(false);
            }
            let seq = if self.authority { self.next_seq += 1; Some(self.next_seq) } else { seq };
            self.log.insert(op.id(), (seq, seq.is_some(), op.clone()));
            Ok(true)
        }
        fn ops_after(&mut self, after: i64, limit: i64) -> Result<Vec<(i64, Op)>> {
            let mut v: Vec<_> = self.log.values()
                .filter_map(|(s, _, o)| s.filter(|s| *s > after).map(|s| (s, o.clone())))
                .collect();
            v.sort_by_key(|(s, _)| *s);
            v.truncate(limit as usize);
            Ok(v)
        }
        fn unsent(&mut self) -> Result<Vec<Op>> {
            Ok(self.log.values().filter(|(_, sent, _)| !sent).map(|(_, _, o)| o.clone()).collect())
        }
        fn mark_sent(&mut self, ids: &[String]) -> Result<()> {
            for id in ids { if let Some(e) = self.log.get_mut(id) { e.1 = true; } }
            Ok(())
        }
        fn field(&mut self, task: &str, field: Field) -> Result<Option<FieldState>> {
            Ok(self.fields.get(&(task.to_string(), field)).cloned())
        }
        fn put_field(&mut self, task: &str, st: &FieldState) -> Result<()> {
            self.fields.insert((task.to_string(), st.value.field()), st.clone());
            Ok(())
        }
        fn note_task(&mut self, task: &str, ms: u64) -> Result<()> {
            let c = self.created.entry(task.to_string()).or_insert(ms);
            *c = (*c).min(ms);
            Ok(())
        }
        fn tasks(&mut self) -> Result<Vec<Task>> {
            let mut out: Vec<Task> = self.created.iter().map(|(id, c)| {
                let mut t = Task { id: id.clone(), created_ms: *c, ..Default::default() };
                if let Some(FieldState { value: FieldValue::Title(s), .. }) = self.fields.get(&(id.clone(), Field::Title)) { t.title = s.clone(); }
                if let Some(FieldState { value: FieldValue::Done(d), .. }) = self.fields.get(&(id.clone(), Field::Done)) { t.done = *d; }
                t
            }).collect();
            out.sort_by(|a, b| a.id.cmp(&b.id));
            Ok(out)
        }
        fn meta(&mut self, key: &str) -> Result<Option<String>> { Ok(self.meta.get(key).cloned()) }
        fn set_meta(&mut self, key: &str, val: &str) -> Result<()> { self.meta.insert(key.into(), val.into()); Ok(()) }
    }
}

#[cfg(test)]
mod tests;
