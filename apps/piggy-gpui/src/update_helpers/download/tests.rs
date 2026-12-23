use super::*;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::time::Instant;

// Exercise the real transport configuration without inheriting a machine proxy.
fn start_download(
    dir: &Path,
    listener: &TcpListener,
    cancel: Arc<AtomicBool>,
) -> mpsc::Receiver<Result<PathBuf, String>> {
    let dir = dir.to_owned();
    let url = format!("http://{}/artifact", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let manifest = serde_json::from_value(serde_json::json!({
            "version": "1.2.3", "url":"https://example.org/piggy.tar.gz","kind":"archive", "signature":"00",
            "size": 4,
            "sha256": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
        }))
        .unwrap();
        let agent = Sources::default()
            .network_config()
            .unwrap()
            .proxy(None)
            .build()
            .into();
        let result = download_from(&dir, &agent, &url, &manifest, Some(cancel), None);
        let _ = tx.send(result);
    });
    rx
}

fn accept_request(listener: &TcpListener, method: &str) -> TcpStream {
    use std::io::BufRead;
    listener.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(Instant::now() < deadline, "no incoming {method}");
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => panic!("accept: {e}"),
        }
    };
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let mut line = String::new();
    std::io::BufReader::new(&mut stream)
        .read_line(&mut line)
        .unwrap();
    assert!(line.starts_with(method), "{line}");
    stream
}

#[test]
fn silent_server_bounds_cancelled_worker_lifetime() {
    let dir = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let rx = start_download(dir.path(), &listener, cancel.clone());
    let _stalled = accept_request(&listener, "GET ");
    let started = Instant::now();
    cancel.store(true, Ordering::SeqCst);
    // No response, EOF, or server-side wakeup: per-read timeout must release the worker.
    let result = rx.recv_timeout(Duration::from_secs(9)).unwrap();
    assert_eq!(result.unwrap_err(), DOWNLOAD_CANCELLED);
    eprintln!("silent server worker drained after {:?}", started.elapsed());
}

#[test]
fn cancelled_worker_cannot_delete_retry_in_progress() {
    let dir = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    // Stall A while validating a previous partial download. Keep its socket
    // open until B has actually written body bytes to its own file.
    let a = dir.path().join("piggy-1.2.3-archive.part");
    std::fs::write(&a, b"te").unwrap();
    write_part_meta(
        &part_meta_path(&a),
        &PartMeta {
            version: "1.2.3-archive".into(),
            size: 4,
            etag: Some("\"abc\"".into()),
            last_modified: None,
            updated_at: now_ms(),
        },
    )
    .unwrap();
    let old = start_download(dir.path(), &listener, cancel.clone());
    let first = accept_request(&listener, "HEAD ");
    let prefix = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nETag: \"abc\"\r\n\r\nte";
    let wait_for_part = |name: &str| {
        let path = dir.path().join(name);
        let deadline = Instant::now() + Duration::from_secs(2);
        while std::fs::read(&path).unwrap_or_default() != b"te" {
            assert!(Instant::now() < deadline, "missing {name}");
            std::thread::sleep(Duration::from_millis(5));
        }
        path
    };
    cancel.store(true, Ordering::SeqCst);
    let retry = start_download(dir.path(), &listener, Arc::new(AtomicBool::new(false)));
    let mut second = accept_request(&listener, "GET ");
    second.write_all(prefix).unwrap();
    let b = wait_for_part("piggy-1.2.3-archive.1.part");
    drop(first);
    assert_eq!(
        old.recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap_err(),
        DOWNLOAD_CANCELLED
    );
    assert!(!a.exists() && !part_meta_path(&a).exists());
    assert_eq!(std::fs::read(&b).unwrap(), b"te");
    assert!(part_meta_path(&b).exists());
    second.write_all(b"st").unwrap();
    let file = retry.recv_timeout(Duration::from_secs(2)).unwrap().unwrap();
    assert_eq!(std::fs::read(file).unwrap(), b"test");
}
