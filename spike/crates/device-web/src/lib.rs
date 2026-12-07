//! The web bridge: the device facade exported to a dedicated Web Worker.
//! SQLite runs on OPFS through the sahpool VFS (one owner at a time).
use device::Device;
use sqlite_wasm_rs::WasmOsCallback;
use sqlite_wasm_vfs::sahpool::{install, OpfsSAHPoolCfgBuilder, OpfsSAHPoolUtil};
use store_sqlite::SqliteStore;
use wasm_bindgen::prelude::*;

fn js<E: std::fmt::Display>(e: E) -> JsError { JsError::new(&e.to_string()) }

#[wasm_bindgen]
pub struct Core {
    dev: Option<Device<SqliteStore>>,
    pool: OpfsSAHPoolUtil,
}

#[wasm_bindgen]
impl Core {
    /// Install the OPFS VFS and open the database. Fails if another tab holds it.
    pub async fn open(fresh_node: f64) -> Result<Core, JsError> {
        let cfg = OpfsSAHPoolCfgBuilder::new().directory("roji-spike").build();
        let pool = install::<WasmOsCallback>(&cfg, true).await.map_err(js)?;
        let conn = rusqlite::Connection::open("roji.db").map_err(js)?;
        let store = SqliteStore::new(conn).map_err(js)?;
        let dev = Device::open(store, fresh_node as u64).map_err(js)?;
        Ok(Core { dev: Some(dev), pool })
    }

    fn d(&mut self) -> Result<&mut Device<SqliteStore>, JsError> {
        self.dev.as_mut().ok_or_else(|| JsError::new("released"))
    }

    pub fn node(&mut self) -> Result<String, JsError> { Ok(format!("{:x}", self.d()?.node())) }
    pub fn dispatch(&mut self, msg: &str, now: f64) -> Result<(), JsError> { self.d()?.dispatch(msg, now as u64).map_err(js) }
    pub fn query(&mut self, q: &str) -> Result<String, JsError> { self.d()?.query(q).map_err(js) }
    pub fn outbox(&mut self) -> Result<String, JsError> { self.d()?.outbox().map_err(js) }
    pub fn mark_sent(&mut self, ids: &str) -> Result<(), JsError> {
        let ids: Vec<String> = serde_json::from_str(ids).map_err(js)?;
        self.d()?.mark_sent(&ids).map_err(js)
    }
    pub fn cursor(&mut self) -> Result<f64, JsError> { Ok(self.d()?.cursor().map_err(js)? as f64) }
    pub fn receive(&mut self, pull: &str, now: f64) -> Result<bool, JsError> { self.d()?.receive(pull, now as u64).map_err(js) }

    /// Close the database and release the OPFS handles so another tab can take over.
    pub fn release(&mut self) -> Result<(), JsError> {
        self.dev = None;
        self.pool.pause().map_err(js)
    }
    /// Take the handles back after `release`.
    pub async fn reacquire(&mut self) -> Result<(), JsError> {
        self.pool.resume().await.map_err(js)?;
        let conn = rusqlite::Connection::open("roji.db").map_err(js)?;
        let store = SqliteStore::new(conn).map_err(js)?;
        self.dev = Some(Device::open(store, 0).map_err(js)?);
        Ok(())
    }
}
