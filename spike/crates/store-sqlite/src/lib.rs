//! The Store on SQLite: rusqlite natively, sqlite-wasm-rs (OPFS) in the browser.
use anyhow::Result;
use domain::{Field, FieldValue, Op, Task};
use rusqlite::{params, Connection, OptionalExtension};
use sync::{FieldState, Store};

pub struct SqliteStore {
    pub conn: Connection,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS ops (id TEXT PRIMARY KEY, seq INTEGER, sent INTEGER NOT NULL, body TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS ops_unsent ON ops(sent) WHERE sent = 0;
CREATE TABLE IF NOT EXISTS fields (task TEXT NOT NULL, field TEXT NOT NULL, value TEXT NOT NULL, origin TEXT NOT NULL, hlc TEXT NOT NULL, PRIMARY KEY (task, field));
CREATE TABLE IF NOT EXISTS tasks (id TEXT PRIMARY KEY, created_ms INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, val TEXT NOT NULL);
";

impl SqliteStore {
    pub fn new(conn: Connection) -> Result<Self> {
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }
    pub fn open(path: &str) -> Result<Self> {
        Self::new(Connection::open(path)?)
    }
}

fn fname(f: Field) -> &'static str {
    match f { Field::Title => "Title", Field::Done => "Done" }
}

impl Store for SqliteStore {
    fn begin(&mut self) -> Result<()> { self.conn.execute_batch("BEGIN")?; Ok(()) }
    fn commit(&mut self) -> Result<()> { self.conn.execute_batch("COMMIT")?; Ok(()) }
    fn insert_op(&mut self, op: &Op, seq: Option<i64>) -> Result<bool> {
        let n = self.conn.execute(
            "INSERT INTO ops (id, seq, sent, body) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(id) DO NOTHING",
            params![op.id(), seq, seq.is_some() as i64, serde_json::to_string(op)?],
        )?;
        if n == 0 && seq.is_some() {
            self.conn.execute("UPDATE ops SET seq = ?2, sent = 1 WHERE id = ?1", params![op.id(), seq])?;
        }
        Ok(n == 1)
    }
    fn ops_after(&mut self, after: i64, limit: i64) -> Result<Vec<(i64, Op)>> {
        let mut st = self.conn.prepare("SELECT seq, body FROM ops WHERE seq > ?1 ORDER BY seq LIMIT ?2")?;
        let rows = st.query_map(params![after, limit], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        rows.map(|r| { let (s, b) = r?; Ok((s, serde_json::from_str(&b)?)) }).collect()
    }
    fn unsent(&mut self) -> Result<Vec<Op>> {
        let mut st = self.conn.prepare("SELECT body FROM ops WHERE sent = 0")?;
        let rows = st.query_map([], |r| r.get::<_, String>(0))?;
        rows.map(|b| Ok(serde_json::from_str(&b?)?)).collect()
    }
    fn mark_sent(&mut self, ids: &[String]) -> Result<()> {
        for id in ids { self.conn.execute("UPDATE ops SET sent = 1 WHERE id = ?1", [id])?; }
        Ok(())
    }
    fn field(&mut self, task: &str, field: Field) -> Result<Option<FieldState>> {
        let r = self.conn.query_row(
            "SELECT value, origin, hlc FROM fields WHERE task = ?1 AND field = ?2",
            params![task, fname(field)],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
        ).optional()?;
        r.map(|(v, o, h)| Ok(FieldState { value: serde_json::from_str(&v)?, origin: serde_json::from_str(&o)?, hlc: serde_json::from_str(&h)? })).transpose()
    }
    fn put_field(&mut self, task: &str, st: &FieldState) -> Result<()> {
        self.conn.execute(
            "INSERT INTO fields (task, field, value, origin, hlc) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(task, field) DO UPDATE SET value = excluded.value, origin = excluded.origin, hlc = excluded.hlc",
            params![task, fname(st.value.field()), serde_json::to_string(&st.value)?, serde_json::to_string(&st.origin)?, serde_json::to_string(&st.hlc)?],
        )?;
        Ok(())
    }
    fn note_task(&mut self, task: &str, ms: u64) -> Result<()> {
        self.conn.execute(
            "INSERT INTO tasks (id, created_ms) VALUES (?1, ?2) ON CONFLICT(id) DO UPDATE SET created_ms = MIN(created_ms, excluded.created_ms)",
            params![task, ms as i64],
        )?;
        Ok(())
    }
    fn tasks(&mut self) -> Result<Vec<Task>> {
        let mut st = self.conn.prepare(
            "SELECT t.id, t.created_ms, ti.value, d.value FROM tasks t
             LEFT JOIN fields ti ON ti.task = t.id AND ti.field = 'Title'
             LEFT JOIN fields d ON d.task = t.id AND d.field = 'Done' ORDER BY t.id",
        )?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, Option<String>>(3)?)))?;
        rows.map(|r| {
            let (id, c, ti, d) = r?;
            let mut t = Task { id, created_ms: c as u64, ..Default::default() };
            if let Some(FieldValue::Title(s)) = ti.map(|v| serde_json::from_str(&v)).transpose()? { t.title = s; }
            if let Some(FieldValue::Done(b)) = d.map(|v| serde_json::from_str(&v)).transpose()? { t.done = b; }
            Ok(t)
        }).collect()
    }
    fn meta(&mut self, key: &str) -> Result<Option<String>> {
        Ok(self.conn.query_row("SELECT val FROM meta WHERE key = ?1", [key], |r| r.get(0)).optional()?)
    }
    fn set_meta(&mut self, key: &str, val: &str) -> Result<()> {
        self.conn.execute("INSERT INTO meta (key, val) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET val = excluded.val", [key, val])?;
        Ok(())
    }
}

