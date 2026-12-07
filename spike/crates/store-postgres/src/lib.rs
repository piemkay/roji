//! The Store on PostgreSQL, blocking (the `postgres` crate). The server calls it off its async threads.
use anyhow::Result;
use domain::{Field, FieldValue, Op, Task};
use postgres::{Client, NoTls};
use sync::{FieldState, Store};

pub struct PgStore {
    pub client: Client,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS ops (id TEXT PRIMARY KEY, seq BIGSERIAL UNIQUE, body JSONB NOT NULL);
CREATE TABLE IF NOT EXISTS fields (task TEXT NOT NULL, field TEXT NOT NULL, value JSONB NOT NULL, origin JSONB NOT NULL, hlc JSONB NOT NULL, PRIMARY KEY (task, field));
CREATE TABLE IF NOT EXISTS tasks (id TEXT PRIMARY KEY, created_ms BIGINT NOT NULL);
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, val TEXT NOT NULL);
";

impl PgStore {
    pub fn connect(url: &str) -> Result<Self> {
        let mut client = Client::connect(url, NoTls)?;
        client.batch_execute(SCHEMA)?;
        Ok(Self { client })
    }
}

fn fname(f: Field) -> &'static str {
    match f { Field::Title => "Title", Field::Done => "Done" }
}

impl Store for PgStore {
    fn begin(&mut self) -> Result<()> { self.client.batch_execute("BEGIN")?; Ok(()) }
    fn commit(&mut self) -> Result<()> { self.client.batch_execute("COMMIT")?; Ok(()) }
    /// The authority assigns its own sequence number.
    fn insert_op(&mut self, op: &Op, _seq: Option<i64>) -> Result<bool> {
        let n = self.client.execute(
            "INSERT INTO ops (id, body) VALUES ($1, $2) ON CONFLICT (id) DO NOTHING",
            &[&op.id(), &serde_json::to_value(op)?],
        )?;
        Ok(n == 1)
    }
    fn ops_after(&mut self, after: i64, limit: i64) -> Result<Vec<(i64, Op)>> {
        let rows = self.client.query("SELECT seq, body FROM ops WHERE seq > $1 ORDER BY seq LIMIT $2", &[&after, &limit])?;
        rows.iter().map(|r| Ok((r.get(0), serde_json::from_value(r.get(1))?))).collect()
    }
    fn unsent(&mut self) -> Result<Vec<Op>> { Ok(vec![]) }
    fn mark_sent(&mut self, _ids: &[String]) -> Result<()> { Ok(()) }
    fn field(&mut self, task: &str, field: Field) -> Result<Option<FieldState>> {
        let r = self.client.query_opt("SELECT value, origin, hlc FROM fields WHERE task = $1 AND field = $2", &[&task, &fname(field)])?;
        r.map(|r| Ok(FieldState { value: serde_json::from_value(r.get(0))?, origin: serde_json::from_value(r.get(1))?, hlc: serde_json::from_value(r.get(2))? })).transpose()
    }
    fn put_field(&mut self, task: &str, st: &FieldState) -> Result<()> {
        self.client.execute(
            "INSERT INTO fields (task, field, value, origin, hlc) VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (task, field) DO UPDATE SET value = excluded.value, origin = excluded.origin, hlc = excluded.hlc",
            &[&task, &fname(st.value.field()), &serde_json::to_value(&st.value)?, &serde_json::to_value(st.origin)?, &serde_json::to_value(st.hlc)?],
        )?;
        Ok(())
    }
    fn note_task(&mut self, task: &str, ms: u64) -> Result<()> {
        self.client.execute(
            "INSERT INTO tasks (id, created_ms) VALUES ($1, $2) ON CONFLICT (id) DO UPDATE SET created_ms = LEAST(tasks.created_ms, excluded.created_ms)",
            &[&task, &(ms as i64)],
        )?;
        Ok(())
    }
    fn tasks(&mut self) -> Result<Vec<Task>> {
        let rows = self.client.query(
            "SELECT t.id, t.created_ms, ti.value, d.value FROM tasks t
             LEFT JOIN fields ti ON ti.task = t.id AND ti.field = 'Title'
             LEFT JOIN fields d ON d.task = t.id AND d.field = 'Done' ORDER BY t.id", &[])?;
        rows.iter().map(|r| {
            let mut t = Task { id: r.get(0), created_ms: r.get::<_, i64>(1) as u64, ..Default::default() };
            if let Some(v) = r.get::<_, Option<serde_json::Value>>(2) { if let FieldValue::Title(s) = serde_json::from_value(v)? { t.title = s; } }
            if let Some(v) = r.get::<_, Option<serde_json::Value>>(3) { if let FieldValue::Done(b) = serde_json::from_value(v)? { t.done = b; } }
            Ok(t)
        }).collect()
    }
    fn meta(&mut self, key: &str) -> Result<Option<String>> {
        Ok(self.client.query_opt("SELECT val FROM meta WHERE key = $1", &[&key])?.map(|r| r.get(0)))
    }
    fn set_meta(&mut self, key: &str, val: &str) -> Result<()> {
        self.client.execute("INSERT INTO meta (key, val) VALUES ($1, $2) ON CONFLICT (key) DO UPDATE SET val = excluded.val", &[&key, &val])?;
        Ok(())
    }
}
