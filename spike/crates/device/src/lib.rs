//! The facade every shell talks to: dispatch, query, and the sync hooks.
//! Messages cross as JSON. The host supplies the clock and does the network.
use anyhow::{anyhow, Result};
use domain::{Hlc, Op, Origin};
use serde::{Deserialize, Serialize};
use sync::Store;
use typeshare::typeshare;

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type", content = "content")]
pub enum Msg {
    Capture(capture::Command),
    Today(today::Command),
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Query {
    Today,
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Push {
    pub ops: Vec<Op>,
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SeqOp {
    #[typeshare(serialized_as = "number")]
    pub seq: i64,
    pub op: Op,
}

#[typeshare]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Pull {
    pub ops: Vec<SeqOp>,
}

pub struct Device<S: Store> {
    pub store: S,
    hlc: Hlc,
}

impl<S: Store> Device<S> {
    /// `fresh_node` is used only the first time, when the store has no node id.
    pub fn open(mut store: S, fresh_node: u64) -> Result<Self> {
        let hlc = match store.meta("hlc")? {
            Some(h) => serde_json::from_str(&h)?,
            None => {
                let h = Hlc { node: fresh_node, ..Default::default() };
                store.set_meta("hlc", &serde_json::to_string(&h)?)?;
                h
            }
        };
        Ok(Self { store, hlc })
    }

    pub fn node(&self) -> u64 { self.hlc.node }

    pub fn dispatch(&mut self, msg: &str, now_ms: u64) -> Result<()> {
        let msg: Msg = serde_json::from_str(msg)?;
        let changes = match msg {
            Msg::Capture(c) => capture::handle(c),
            Msg::Today(c) => today::handle(c),
        }.map_err(|e| anyhow!(e))?;
        self.store.begin()?;
        for ch in changes {
            self.hlc = sync::tick(self.hlc, now_ms);
            let op = Op { task: ch.task, set: ch.set, origin: Origin::Hand, hlc: self.hlc };
            sync::apply(&mut self.store, &op, None)?;
        }
        self.store.set_meta("hlc", &serde_json::to_string(&self.hlc)?)?;
        self.store.commit()
    }

    pub fn query(&mut self, q: &str) -> Result<String> {
        let q: Query = serde_json::from_str(q)?;
        match q {
            Query::Today => Ok(serde_json::to_string(&today::view(&self.store.tasks()?))?),
        }
    }

    pub fn outbox(&mut self) -> Result<String> {
        Ok(serde_json::to_string(&Push { ops: self.store.unsent()? })?)
    }

    pub fn mark_sent(&mut self, ids: &[String]) -> Result<()> {
        self.store.mark_sent(ids)
    }

    pub fn cursor(&mut self) -> Result<i64> {
        Ok(self.store.meta("cursor")?.map(|c| c.parse()).transpose()?.unwrap_or(0))
    }

    /// Apply what the server sent. Returns whether anything changed.
    pub fn receive(&mut self, pull: &str, now_ms: u64) -> Result<bool> {
        let pull: Pull = serde_json::from_str(pull)?;
        let mut changed = false;
        self.store.begin()?;
        let mut cursor = self.cursor()?;
        for SeqOp { seq, op } in pull.ops {
            self.hlc = sync::observe(self.hlc, op.hlc, now_ms);
            changed |= sync::apply(&mut self.store, &op, Some(seq))?;
            cursor = cursor.max(seq);
        }
        self.store.set_meta("cursor", &cursor.to_string())?;
        self.store.set_meta("hlc", &serde_json::to_string(&self.hlc)?)?;
        self.store.commit()?;
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use store_sqlite::SqliteStore;

    #[test]
    fn capture_shows_on_today_and_survives_reopen() {
        let dir = std::env::temp_dir().join(format!("roji-spike-{}.db", std::process::id()));
        let path = dir.to_str().unwrap();
        {
            let mut d = Device::open(SqliteStore::open(path).unwrap(), 7).unwrap();
            d.dispatch(r#"{"type":"Capture","content":{"type":"Capture","content":{"id":"a","title":"buy milk"}}}"#, 1000).unwrap();
        }
        let mut d = Device::open(SqliteStore::open(path).unwrap(), 8).unwrap();
        assert_eq!(d.node(), 7);
        let v = d.query(r#""Today""#).unwrap();
        assert!(v.contains("buy milk"), "{v}");
        assert!(d.outbox().unwrap().contains("buy milk"));
        std::fs::remove_file(path).ok();
    }
}
