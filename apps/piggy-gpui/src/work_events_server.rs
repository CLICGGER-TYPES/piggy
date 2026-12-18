//! A single loopback HTTP/1 worker. Bodies are bounded before JSON decoding.
//! No GPUI state crosses threads and only the worker writes the ledger.
mod discovery;
#[cfg(test)]
mod tests;

use discovery::{Discovery, ROLE};
use http_body_util::{BodyExt, Full, LengthLimitError, Limited};
use hyper::{
    Method, Request, Response,
    body::{Bytes, Incoming},
    header,
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::TokioIo;
use piggy_core::work_events::*;
use serde_json::{Value, json};
use std::{
    convert::Infallible,
    io,
    net::TcpListener,
    path::Path,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;
use tokio::sync::oneshot;

const SINGLE_BODY_LIMIT: usize = 16_384;
const BATCH_BODY_LIMIT: usize = 262_144;
const MAX_HEADER_SIZE: usize = 16_384;
const TIMEOUT: Duration = Duration::from_secs(10);

type Reply = Response<Full<Bytes>>;

fn response(status: u16, body: Value) -> Reply {
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CACHE_CONTROL, "no-store");
    if status == 429 {
        builder = builder.header(header::RETRY_AFTER, "60");
    }
    builder
        .body(Full::new(Bytes::from(body.to_string())))
        .expect("static headers")
}

fn error(WorkError(status, reason): WorkError) -> Reply {
    response(status, json!({"ok":false,"reason":reason}))
}

struct Endpoint {
    host: String,
    bearer: String,
    pair_bearer: Option<String>,
    ledger: Mutex<Ledger>,
    total: Arc<AtomicU64>,
    earned_xp: Arc<AtomicU64>,
    growing: Arc<AtomicBool>,
}

fn json_type(value: &str) -> bool {
    let (mime, charset) = value.split_once(';').unwrap_or((value, "charset=utf-8"));
    mime.trim_end().eq_ignore_ascii_case("application/json")
        && charset.trim_start().eq_ignore_ascii_case("charset=utf-8")
}

impl Endpoint {
    async fn handle(&self, request: Request<Incoming>) -> Result<Reply, WorkError> {
        let headers = request.headers();
        let one = |key: header::HeaderName| {
            let mut all = headers.get_all(key).iter();
            let first = all.next()?;
            all.next().is_none().then_some(first.as_bytes())
        };
        if headers.contains_key(header::ORIGIN) || one(header::HOST) != Some(self.host.as_bytes()) {
            return Err(WorkError(403, "forbidden"));
        }
        let path = request.uri().path_and_query().map_or("", |p| p.as_str());
        let pair = path == "/pair/info" && self.pair_bearer.is_some();
        let expected = if pair {
            self.pair_bearer.as_ref().unwrap()
        } else {
            &self.bearer
        };
        if !one(header::AUTHORIZATION).is_some_and(|s| bool::from(s.ct_eq(expected.as_bytes()))) {
            return Err(WorkError(401, "unauthorized"));
        }
        if request.uri().scheme().is_some() || request.uri().authority().is_some() {
            return Err(WorkError(404, "not found"));
        }
        if request.method() == Method::GET && pair {
            return Ok(response(
                200,
                json!({"ok":true,"role":"piggy-pair","version":1,"hasPig":true,"busy":false,"client":"piggy"}),
            ));
        }
        if request.method() == Method::GET && path == "/health" {
            return Ok(response(
                200,
                json!({
                    "ok":true,"role":ROLE,"version":WORK_EVENT_VERSION,"eventTypes":WORK_EVENT_TYPES,
                    "receiptWindowMs":WORK_EVENT_WINDOW_MS,"batchLimit":WORK_EVENT_BATCH_LIMIT,
                    "acknowledgement":"game-committed","client":"piggy"
                }),
            ));
        }
        let batch = path == "/events/batch";
        if request.method() != Method::POST || (!batch && path != "/events") {
            return Err(WorkError(404, "not found"));
        }
        if headers.contains_key(header::CONTENT_ENCODING)
            || !one(header::CONTENT_TYPE)
                .and_then(|s| std::str::from_utf8(s).ok())
                .is_some_and(json_type)
        {
            return Err(WorkError(415, "json required"));
        }
        let limit = if batch {
            BATCH_BODY_LIMIT
        } else {
            SINGLE_BODY_LIMIT
        };
        let too_large = WorkError(413, "body too large");
        if request
            .headers()
            .get(header::CONTENT_LENGTH)
            .and_then(|s| s.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
            .is_some_and(|n| n > limit as u64)
        {
            return Err(too_large);
        }
        let body = Limited::new(request.into_body(), limit)
            .collect()
            .await
            .map_err(|e| {
                if e.is::<LengthLimitError>() {
                    too_large
                } else {
                    WorkError(400, "invalid json")
                }
            })?;
        let payload: Value =
            serde_json::from_slice(&body.to_bytes()).map_err(|_| WorkError(400, "invalid json"))?;
        let events = if batch {
            batch_events(&payload)?
        } else {
            std::slice::from_ref(&payload)
        };
        let unavailable = WorkError(503, "game commit unavailable");
        let mut ledger = self.ledger.lock().map_err(|_| unavailable)?;
        let now = crate::now_ms();
        let day = self
            .growing
            .load(Ordering::Acquire)
            .then(|| crate::local_day_key(now));
        let outcomes = ledger
            .ingest_for_day(events, now, day.as_deref())
            .map_err(|_| unavailable)?;
        self.earned_xp.store(ledger.earned_xp(), Ordering::Release);
        self.total.store(ledger.total(), Ordering::Release);
        if let Err(err) = outcomes[0]
            && (!batch || (err.0 == 429 && outcomes.iter().all(|r| *r == Err(err))))
        {
            return Err(err);
        }
        let mut results = events
            .iter()
            .zip(outcomes)
            .map(|(raw, result)| match result {
                Ok(outcome) => {
                    let accepted = outcome == Outcome::Accepted;
                    let mut item =
                        json!({"ok":true,"accepted":accepted,"duplicate":!accepted,"id":raw["id"]});
                    if batch {
                        // PR #155 batch clients also use these string fields.
                        item["status"] = json!(if accepted { "applied" } else { "duplicate" });
                        item["disposition"] = json!("applied");
                    }
                    item
                }
                Err(WorkError(status, reason)) => {
                    let mut result = json!({"ok":false,"status":status,"reason":reason});
                    if let Some(id) = raw["id"].as_str().filter(|s| !s.is_empty()) {
                        result["id"] = json!(id);
                    }
                    result
                }
            });
        let json = if batch {
            json!({"ok":true,"results":results.collect::<Vec<_>>()})
        } else {
            results.next().expect("single event")
        };
        Ok(response(200, json))
    }

    async fn serve(
        self: Arc<Self>,
        listener: tokio::net::TcpListener,
        mut stop: oneshot::Receiver<()>,
    ) {
        let mut connections = tokio::task::JoinSet::new();
        loop {
            tokio::select! {
                _ = &mut stop => break,
                Some(_) = connections.join_next(), if !connections.is_empty() => {},
                accepted = listener.accept(), if connections.len() < 32 => {
                    let Ok((socket,_)) = accepted else {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    };
                    let endpoint = self.clone();
                    connections.spawn(async move {
                        let service = service_fn(move |request| {
                            let endpoint = endpoint.clone();
                            async move {
                                Ok::<_,Infallible>(endpoint.handle(request).await.unwrap_or_else(error))
                            }
                        });
                        let mut builder = http1::Builder::new();
                        builder.keep_alive(false).max_buf_size(MAX_HEADER_SIZE);
                        let request = builder.serve_connection(TokioIo::new(socket),service);
                        let _ = tokio::time::timeout(TIMEOUT,request).await;
                    });
                }
            }
        }
    }
}

// The signal handler exits without running destructors. Give it only weak
// access to the same ownership checks used on a normal GUI exit.
static DISCOVERY: Mutex<Weak<Discovery>> = Mutex::new(Weak::new());
#[cfg(target_os = "linux")]
pub(crate) fn cleanup_on_signal() {
    if let Ok(guard) = DISCOVERY.lock()
        && let Some(files) = guard.upgrade()
    {
        files.cleanup();
    }
}

struct Server {
    stop: Option<oneshot::Sender<()>>,
    worker: Option<thread::JoinHandle<()>>,
    total: Arc<AtomicU64>,
    earned_xp: Arc<AtomicU64>,
    growing: Arc<AtomicBool>,
    discovery: Arc<Discovery>,
    port: u16,
}

impl Server {
    fn start(root: &Path, marker: Option<&Path>) -> io::Result<Self> {
        let directory = root.join("work-endpoint");
        discovery::private_directory(&directory)?;
        let directory = directory.canonicalize()?;
        let ledger = Ledger::open(directory.join("receipts.json"))?;
        let total = Arc::new(AtomicU64::new(ledger.total()));
        let earned_xp = Arc::new(AtomicU64::new(ledger.earned_xp()));
        let growing = Arc::new(AtomicBool::new(false));
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let socket = {
            let _entered = runtime.enter();
            tokio::net::TcpListener::from_std(listener)?
        };
        let discovery = Arc::new(Discovery::publish(&directory, marker, port)?);
        let endpoint = Arc::new(Endpoint {
            host: format!("127.0.0.1:{port}"),
            bearer: format!("Bearer {}", discovery.token),
            pair_bearer: discovery.pair_token.as_ref().map(|s| format!("Bearer {s}")),
            ledger: Mutex::new(ledger),
            total: total.clone(),
            earned_xp: earned_xp.clone(),
            growing: growing.clone(),
        });
        let (stop, rx) = oneshot::channel();
        let worker = thread::Builder::new()
            .name("piggy-work-events".into())
            .spawn(move || runtime.block_on(endpoint.serve(socket, rx)))?;
        Ok(Self {
            stop: Some(stop),
            worker: Some(worker),
            total,
            earned_xp,
            growing,
            discovery,
            port,
        })
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[derive(Default)]
pub(crate) struct WorkService {
    server: Option<Server>,
    enabled: bool,
    pub default_profile: bool,
    last_count: u64,
    last_reaction: Option<Instant>,
}

impl WorkService {
    pub fn status(&self) -> String {
        match &self.server {
            Some(server) => format!(
                "正在监听 127.0.0.1:{} · 已接收 {} 条",
                server.port,
                server.total.load(Ordering::Acquire)
            ),
            None if self.enabled => "监听失败，请检查存档目录权限后重新开启".into(),
            None => "已关闭，暂停接收本机事件".into(),
        }
    }

    fn sync(&mut self, enabled: bool, root: &Path) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        if enabled {
            let marker = discovery::marker_dir(root, self.default_profile);
            match Server::start(root, marker.as_deref()) {
                Ok(server) => {
                    *DISCOVERY.lock().unwrap() = Arc::downgrade(&server.discovery);
                    self.last_count = server.total.load(Ordering::Acquire);
                    self.server = Some(server);
                }
                Err(err) => eprintln!("本机工作事件接口启动失败：{err}"),
            }
        } else {
            self.server = None;
        }
    }
}

impl crate::PiggyPanel {
    pub(crate) fn sync_work_events(&mut self) {
        if let Some(store) = &self.store
            && let Some(root) = store.native_path().parent()
        {
            self.work_events
                .sync(self.view.work_events_on && self.save.is_some(), root);
            if let Some(server) = &self.work_events.server {
                server
                    .growing
                    .store(self.view.hatched && !self.view.dead, Ordering::Release);
            }
        }
    }

    pub(crate) fn poll_work_events(&mut self, cx: &mut gpui::Context<Self>) {
        self.sync_work_events();
        let Some(server) = &self.work_events.server else {
            return;
        };
        let count = server.total.load(Ordering::Acquire);
        let earned = server.earned_xp.load(Ordering::Acquire);
        let changed = count != self.work_events.last_count;
        self.work_events.last_count = count;
        if changed {
            cx.notify();
        }
        if !self.view.hatched || self.view.dead || self.retry_save.is_some() {
            return;
        }
        if changed
            && self
                .work_events
                .last_reaction
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(45))
        {
            self.work_events.last_reaction = Some(Instant::now());
            self.pet_line(
                piggy_core::motion::PetMotionState::Speak,
                "又完成一步啦，一起加油！".into(),
            );
        }
        // Project durable progress into the normal single-writer save. The
        // watermark and XP are written together, so restart retries are safe.
        if let Some(save) = &self.save
            && let Some(candidate) = apply_work_growth(save, earned)
        {
            let view = crate::PanelView::from_native(&candidate);
            let _ = self.save_change(candidate, crate::PendingChange::View(view));
            cx.notify();
        }
    }
}

fn apply_work_growth(save: &crate::NativeSave, earned: u64) -> Option<crate::NativeSave> {
    let applied = save.owner["workEventXp"].as_u64().unwrap_or(0);
    let points = earned.saturating_sub(applied);
    if points == 0 || !piggy_core::life::hatched(save) || piggy_core::life::dead(save) {
        return None;
    }
    let mut candidate = save.clone();
    candidate.owner["workEventXp"] = json!(earned);
    piggy_core::growth::add_xp(&mut candidate, i64::try_from(points).unwrap_or(i64::MAX));
    Some(candidate)
}
