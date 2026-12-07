//! PROTOTYPE server: the Authority (push/pull over Postgres), one MCP `capture` tool, and the web files.
use anyhow::Result;
use axum::{extract::{Query, State}, http::{HeaderMap, StatusCode}, middleware::{self, Next}, response::{IntoResponse, Response}, routing::{get, post}, Json, Router};
use device::{Pull, Push, SeqOp};
use domain::{Change, Hlc, Op, Origin, FieldValue};
use rmcp::{handler::server::wrapper::Parameters, schemars, tool, tool_router};
use rmcp::transport::streamable_http_server::{session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use store_postgres::PgStore;
use sync::Store;

struct Authority { store: PgStore, hlc: Hlc }

fn now_ms() -> u64 {
    let skew: i64 = std::env::var("ROJI_SERVER_SKEW_MS").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64 + skew) as u64
}

impl Authority {
    fn open(url: &str) -> Result<Self> {
        let mut store = PgStore::connect(url)?;
        let hlc = match store.meta("hlc")? { Some(h) => serde_json::from_str(&h)?, None => Hlc { node: 0x5e5e, ..Default::default() } };
        Ok(Self { store, hlc })
    }
    /// Validate and sequence ops from a device. Devices may only claim hand-set values.
    fn push(&mut self, ops: Vec<Op>) -> Result<Vec<String>> {
        let mut ok = vec![];
        self.store.begin()?;
        for op in ops {
            let valid = op.origin == Origin::Hand && !matches!(&op.set, FieldValue::Title(t) if t.trim().is_empty());
            if valid {
                self.hlc = sync::observe(self.hlc, op.hlc, now_ms());
                sync::apply(&mut self.store, &op, None)?;
            }
            ok.push(op.id()); // invalid ops are acknowledged and dropped, so a device does not retry forever
        }
        self.store.set_meta("hlc", &serde_json::to_string(&self.hlc)?)?;
        self.store.commit()?;
        Ok(ok)
    }
    /// Server-made ops: agent captures and engine results.
    fn local(&mut self, changes: Vec<Change>, origin: Origin) -> Result<()> {
        self.store.begin()?;
        for ch in changes {
            self.hlc = sync::tick(self.hlc, now_ms());
            sync::apply(&mut self.store, &Op { task: ch.task, set: ch.set, origin, hlc: self.hlc }, None)?;
        }
        self.store.set_meta("hlc", &serde_json::to_string(&self.hlc)?)?;
        self.store.commit()
    }
    fn pull(&mut self, after: i64) -> Result<Pull> {
        Ok(Pull { ops: self.store.ops_after(after, 500)?.into_iter().map(|(seq, op)| SeqOp { seq, op }).collect() })
    }
}

type Auth = Arc<Mutex<Authority>>;

struct E(anyhow::Error);
impl IntoResponse for E { fn into_response(self) -> Response { (StatusCode::INTERNAL_SERVER_ERROR, self.0.to_string()).into_response() } }
impl<T: Into<anyhow::Error>> From<T> for E { fn from(e: T) -> Self { E(e.into()) } }

/// Run a blocking Store call off the async threads.
async fn blocking<T: Send + 'static>(a: &Auth, f: impl FnOnce(&mut Authority) -> Result<T> + Send + 'static) -> Result<T> {
    let a = a.clone();
    tokio::task::spawn_blocking(move || f(&mut a.lock().unwrap())).await?
}

async fn push(State(a): State<Auth>, Json(p): Json<Push>) -> Result<Json<Vec<String>>, E> {
    Ok(Json(blocking(&a, move |a| a.push(p.ops)).await?))
}
#[derive(Deserialize)] struct After { after: i64 }
async fn pull(State(a): State<Auth>, Query(q): Query<After>) -> Result<Json<Pull>, E> {
    Ok(Json(blocking(&a, move |a| a.pull(q.after)).await?))
}
#[derive(Deserialize)] struct EngineSet { task: String, title: String }
/// Debug: pretend a model engine set a title.
async fn engine(State(a): State<Auth>, Json(e): Json<EngineSet>) -> Result<&'static str, E> {
    blocking(&a, move |a| a.local(vec![Change { task: e.task, set: FieldValue::Title(e.title) }], Origin::Engine)).await?;
    Ok("ok")
}
async fn tasks(State(a): State<Auth>) -> Result<Json<Vec<domain::Task>>, E> {
    Ok(Json(blocking(&a, |a| a.store.tasks()).await?))
}

// ---- MCP ----
#[derive(Clone)]
struct Mcp { a: Auth }
#[derive(Deserialize, schemars::JsonSchema)]
struct CaptureArgs {
    /// Client-made id, so a retry is not a duplicate.
    id: String,
    title: String,
}
#[tool_router(server_handler)]
impl Mcp {
    #[tool(name = "capture", description = "Capture a task into Roji. It lands on Today.")]
    async fn capture(&self, Parameters(CaptureArgs { id, title }): Parameters<CaptureArgs>) -> Result<String, String> {
        let changes = capture::handle(capture::Command::Capture { id: id.clone(), title }).map_err(|e| e.to_string())?;
        blocking(&self.a, move |a| a.local(changes, Origin::Agent)).await.map_err(|e| e.to_string())?;
        Ok(format!("captured {id}"))
    }
}

async fn capture_token(headers: HeaderMap, req: axum::extract::Request, next: Next) -> Response {
    let want = format!("Bearer {}", std::env::var("ROJI_CAPTURE_TOKEN").unwrap_or_else(|_| "spike-capture".into()));
    if headers.get("authorization").and_then(|v| v.to_str().ok()) != Some(want.as_str()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    next.run(req).await
}

#[tokio::main]
async fn main() -> Result<()> {
    let url = std::env::var("ROJI_DB").unwrap_or_else(|_| "host=localhost port=55432 user=postgres password=spike dbname=postgres".into());
    let web = std::env::var("ROJI_WEB").unwrap_or_else(|_| "web".into());
    let port = std::env::var("PORT").unwrap_or_else(|_| "8787".into());
    // The sync `postgres` client starts its own runtime, so it must be built off the async threads.
    let auth: Auth = Arc::new(Mutex::new(tokio::task::spawn_blocking(move || Authority::open(&url)).await??));

    let a2 = auth.clone();
    let mut cfg = StreamableHttpServerConfig::default();
    cfg.allowed_hosts.push(format!("localhost:{port}"));
    cfg.allowed_hosts.push(format!("127.0.0.1:{port}"));
    let mcp = StreamableHttpService::new(move || Ok(Mcp { a: a2.clone() }), Arc::new(LocalSessionManager::default()), cfg);

    let app = Router::new()
        .route("/sync/push", post(push))
        .route("/sync/pull", get(pull))
        .route("/debug/engine", post(engine))
        .route("/debug/tasks", get(tasks))
        .with_state(auth)
        .nest_service("/mcp", tower::ServiceBuilder::new().layer(middleware::from_fn(capture_token)).service(mcp))
        .fallback_service(tower_http::services::ServeDir::new(web));
    let l = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    eprintln!("roji spike server on http://localhost:{port}");
    axum::serve(l, app).await?;
    Ok(())
}
