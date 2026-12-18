use super::*;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;

impl Server {
    fn headers(&self) -> String {
        format!(
            "Host: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\n",
            self.port, self.discovery.token
        )
    }

    fn request(&self, route: &str, headers: &str, body: &str, expected: u16) -> Value {
        let mut socket = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        write!(
            socket,
            "{route} HTTP/1.1\r\n{headers}Content-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut reply = String::new();
        socket.read_to_string(&mut reply).unwrap();
        let (head, body) = reply.split_once("\r\n\r\n").unwrap();
        assert!(
            head.starts_with(&format!("HTTP/1.1 {expected} ")),
            "{head} {body}"
        );
        assert!(head.contains("content-type: application/json"));
        assert!(head.contains("cache-control: no-store"));
        assert_eq!(head.contains("retry-after: 60"), expected == 429);
        serde_json::from_str(body).unwrap()
    }

    fn post(&self, route: &str, body: Value, status: u16) -> Value {
        self.request(
            route,
            &(self.headers() + "Content-Type: application/json; charset=utf-8\r\n"),
            &body.to_string(),
            status,
        )
    }
}

fn event(id: &str) -> Value {
    json!({"version":1,"source":"dsh","id":id,"type":"message","at":crate::now_ms()})
}

#[test]
fn private_discovery_health_pair_and_cleanup() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let marker = root.join("test-dsh");
    let directory = root.join("work-endpoint");
    let file = directory.join("endpoint.json");
    let pair = directory.join("pair.json");
    let desktop = marker.join("desktop-app.json");
    let server = Server::start(root, Some(&marker)).unwrap();
    let endpoint: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(endpoint["role"], ROLE);
    assert_eq!(endpoint["pid"], std::process::id());
    let token = endpoint["token"].as_str().unwrap();
    assert_eq!(token.len(), 64);
    assert!(
        token
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
    let marker: Value = serde_json::from_slice(&fs::read(&desktop).unwrap()).unwrap();
    assert_eq!(
        marker["external"]["workEndpointDir"],
        json!(directory.canonicalize().unwrap())
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for (path, mode) in [
            (&directory, 0o700),
            (&file, 0o600),
            (&pair, 0o600),
            (&desktop, 0o600),
        ] {
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, mode);
        }
    }
    let health = server.request("GET /health", &server.headers(), "", 200);
    assert_eq!(
        health,
        json!({"ok":true,"role":ROLE,"version":1,"acknowledgement":"game-committed","eventTypes":WORK_EVENT_TYPES,"receiptWindowMs":604800000,"batchLimit":256,"client":"piggy"})
    );
    let headers = server
        .headers()
        .replace(token, server.discovery.pair_token.as_ref().unwrap());
    assert_eq!(
        server.request("GET /pair/info", &headers, "", 200)["role"],
        "piggy-pair"
    );
    server.request("GET /health", &headers, "", 401);
    server.request("GET /pair/info", &server.headers(), "", 401);
    drop(server);
    assert!(!file.exists() && !desktop.exists() && !pair.exists());
    let server = Server::start(root, None).unwrap();
    assert_ne!(server.discovery.token, token);
    assert!(!desktop.exists() && !pair.exists());
    fs::write(&file, b"{}").unwrap();
    drop(server);
    assert!(file.exists());
}

#[test]
fn strict_headers_and_media_limits() {
    let temp = tempfile::tempdir().unwrap();
    let server = Server::start(temp.path(), None).unwrap();
    let headers = server.headers();
    for bad in [
        headers.clone() + "Origin: null\r\n",
        headers.clone() + "Host: localhost\r\n",
        headers.replace("127.0.0.1", "localhost"),
        headers.split_once("\r\n").unwrap().1.into(),
    ] {
        assert_eq!(
            server.request("GET /health", &bad, "", 403)["reason"],
            "forbidden"
        );
    }
    for bad in [
        headers.replace("Bearer", "bearer"),
        headers.clone() + "Authorization: Bearer nope\r\n",
        format!("Host: 127.0.0.1:{}\r\n", server.port),
    ] {
        assert_eq!(
            server.request("GET /health", &bad, "", 401)["reason"],
            "unauthorized"
        );
    }
    for bad in [
        "",
        "Content-Type: text/plain\r\n",
        "Content-Type: application/json; charset=utf-16\r\n",
        "Content-Type: application/json\r\nContent-Encoding: gzip\r\n",
        "Content-Type: application/json\r\nContent-Type: application/json\r\n",
    ] {
        server.request("POST /events", &(headers.clone() + bad), "{}", 415);
    }
    server.request("GET /events", &headers, "", 404);
    let headers = headers + "Content-Type: application/json\r\n";
    server.request("POST /events", &headers, "-", 400);
    server.request(
        "POST /events",
        &headers,
        &"x".repeat(SINGLE_BODY_LIMIT + 1),
        413,
    );
}

#[test]
fn ordered_mixed_batch_and_durable_replay() {
    let temp = tempfile::tempdir().unwrap();
    let server = Server::start(temp.path(), None).unwrap();
    let e = event("one");
    assert_eq!(
        server.post("POST /events", e.clone(), 200),
        json!({"ok":true,"accepted":true,"duplicate":false,"id":"one"})
    );
    let mut extra = e.clone();
    extra["text"] = json!("not allowed");
    assert_eq!(
        server.post("POST /events", extra.clone(), 400)["reason"],
        "invalid work event"
    );
    let mut old = e.clone();
    old["at"] = json!(0);
    assert_eq!(
        server.post("POST /events", old.clone(), 422)["reason"],
        "work event outside receipt window"
    );
    let mut other = e.clone();
    other["source"] = json!("agy");
    let mut conflict = e.clone();
    conflict["type"] = json!("tool");
    let batch = json!({"version":1,"events":[e,other,other,extra,old,conflict]});
    let out = server.post("POST /events/batch", batch, 200);
    let rows = &out["results"];
    assert_eq!(rows[0]["duplicate"], true);
    assert_eq!(rows[0]["status"], "duplicate");
    assert_eq!(rows[1]["status"], "applied");
    assert_eq!(rows[2]["disposition"], "applied");
    assert_eq!(rows[1]["accepted"], true);
    assert_eq!(rows[2]["duplicate"], true);
    assert_eq!(rows[3]["status"], 400);
    assert_eq!(rows[4]["status"], 422);
    assert_eq!(rows[5]["status"], 409);
    assert_eq!(server.total.load(Ordering::Relaxed), 2);
    for bad in [
        json!({"version":1,"events":[]}),
        json!({"version":2,"events":[e]}),
        json!({"version":1,"events":[e],"extra":1}),
        json!({"version":1,"events":vec![&e;257]}),
    ] {
        server.post("POST /events/batch", bad, 400);
    }
    drop(server);
    let restarted = Server::start(temp.path(), None).unwrap();
    assert_eq!(
        restarted.post("POST /events", other, 200)["duplicate"],
        true
    );
    assert_eq!(restarted.total.load(Ordering::Relaxed), 2);
}

#[test]
fn full_ledger_still_acknowledges_retries_and_sets_retry_after() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("work-endpoint");
    fs::create_dir(&dir).unwrap();
    let now = crate::now_ms();
    let rows = (0..WORK_RECEIPT_LIMIT - 1)
        .map(|i| ("dsh", i.to_string(), now, "tool"))
        .collect::<Vec<_>>();
    let data = json!({"version":1,"total":rows.len(),"receipts":rows});
    fs::write(
        dir.join("receipts.json"),
        serde_json::to_vec(&data).unwrap(),
    )
    .unwrap();
    let server = Server::start(temp.path(), None).unwrap();
    let last = event("last");
    let extra = event("extra");
    let batch = json!({"version":1,"events":[last,extra,last]});
    let out = server.post("POST /events/batch", batch, 200);
    assert_eq!(out["results"][0]["accepted"], true);
    assert_eq!(out["results"][1]["status"], 429);
    assert_eq!(out["results"][2]["duplicate"], true);
    assert_eq!(server.total.load(Ordering::Acquire), 100_000);
    server.post(
        "POST /events/batch",
        json!({"version":1,"events":[extra,extra]}),
        429,
    );
    server.post("POST /events", extra, 429);
    assert_eq!(server.post("POST /events", last, 200)["duplicate"], true);
}

#[test]
fn full_batch_replay_concurrency_and_shutdown_with_partial_headers() {
    let temp = tempfile::tempdir().unwrap();
    assert!(discovery::marker_dir(temp.path(), false).is_none());
    let server = Server::start(temp.path(), None).unwrap();
    let mut stalled = TcpStream::connect(("127.0.0.1", server.port)).unwrap();
    stalled.write_all(b"GET /health HTTP/1.1\r\n").unwrap();
    let events = (0..WORK_EVENT_BATCH_LIMIT)
        .map(|i| event(&i.to_string()))
        .collect::<Vec<_>>();
    let data = json!({"version":1,"events":events});
    std::thread::scope(|scope| {
        let requests = (0..4)
            .map(|_| scope.spawn(|| server.post("POST /events/batch", data.clone(), 200)))
            .collect::<Vec<_>>();
        let accepted: usize = requests
            .into_iter()
            .map(|t| {
                t.join().unwrap()["results"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|row| row["accepted"] == true)
                    .count()
            })
            .sum();
        assert_eq!(accepted, WORK_EVENT_BATCH_LIMIT);
    });
    let start = Instant::now();
    drop(server);
    assert!(start.elapsed() < Duration::from_secs(2));
    assert_eq!(
        Ledger::open(temp.path().join("work-endpoint/receipts.json"))
            .unwrap()
            .total(),
        256
    );
}

#[cfg(unix)]
#[test]
fn symlinks_are_rejected_and_our_cleanup_respects_new_owners() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let dir = root.path().join("work-endpoint");
    symlink(other.path(), &dir).unwrap();
    assert!(Server::start(root.path(), None).is_err());
    assert!(!other.path().join("endpoint.json").exists());
    fs::remove_file(&dir).unwrap();
    let server = Server::start(root.path(), Some(other.path())).unwrap();
    let marker = other.path().join("desktop-app.json");
    fs::write(&marker, br#"{"pid":123}"#).unwrap();
    drop(server);
    assert!(marker.exists() && !dir.join("endpoint.json").exists());
}

#[test]
fn work_points_reach_the_resident_once_and_keep_passive_growth() {
    let root = tempfile::tempdir().unwrap();
    let server = Server::start(root.path(), None).unwrap();
    server.post(
        "POST /events",
        json!({"version":1,"type":"turn","source":"dsh","id":"boxed","at":crate::now_ms()}),
        200,
    );
    assert_eq!(server.earned_xp.load(Ordering::Acquire), 0);
    server.growing.store(true, Ordering::Release);
    let mut turn = event("turn");
    turn["type"] = json!("turn");
    let mut tool = event("tool");
    tool["type"] = json!("tool");
    let batch = json!({"version":1,"events":[turn,tool,tool]});
    server.post("POST /events/batch", batch.clone(), 200);
    server.post("POST /events/batch", batch, 200);
    let earned = server.earned_xp.load(Ordering::Acquire);
    assert_eq!(earned, 4);
    let mut save = crate::NativeSave::empty();
    save.pig = json!({"hatched":true,"xp":111,"xpRemainder":1200,"workEventLevels":20});
    let saved = apply_work_growth(&save, earned).unwrap();
    assert_eq!(saved.pig["xp"], 115);
    assert_eq!(saved.pig["xpRemainder"], 1200);
    drop(server);
    let resumed = Server::start(root.path(), None).unwrap();
    assert!(apply_work_growth(&saved, resumed.earned_xp.load(Ordering::Acquire)).is_none());
}
