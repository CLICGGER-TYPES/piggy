//! Minimal room client used by the M3.1 loopback evidence and manual checks.
//!
//! Deliberately not a library client: it performs `hello`, one operation, and
//! prints the JSON reply so shell scripts can chain create/join/state/leave.

use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};

use piggy_room::protocol::PROTOCOL;

const USAGE: &str = "usage: roomctl [--addr ADDR] [--timeout SECS] [--instance NAME]\n\
                     \x20               [--field JSON_POINTER] [--pretty] <op> [options]\n\
                     \x20       roomctl [--socket PATH] [--field JSON_POINTER] admin <ping|stats|dump>\n\n\
                     ops:\n\
                     \x20 create --name NAME\n\
                     \x20 join   --code CODE --name NAME [--token TOKEN]\n\
                     \x20 state  --code CODE --token TOKEN\n\
                     \x20 leave  --code CODE --token TOKEN\n\
                     \x20 ping\n\n\
                     Replies print the full JSON frame unless --field is given.";

struct Args {
    addr: String,
    socket: Option<PathBuf>,
    timeout: Duration,
    instance: String,
    field: Option<String>,
    pretty: bool,
    op: String,
    admin_op: Option<String>,
    name: Option<String>,
    code: Option<String>,
    token: Option<String>,
}

fn main() {
    match run() {
        Ok(()) => {}
        Err(Failure::Protocol(value)) => {
            println!("{}", serde_json::to_string(&value).unwrap_or_default());
            std::process::exit(1);
        }
        Err(Failure::Usage(message)) => {
            eprintln!("roomctl: {message}\n{USAGE}");
            std::process::exit(2);
        }
        Err(Failure::Io(err)) => {
            eprintln!("roomctl: {err}");
            std::process::exit(3);
        }
    }
}

enum Failure {
    Protocol(Value),
    Usage(String),
    Io(Box<dyn Error>),
}

impl From<std::io::Error> for Failure {
    fn from(err: std::io::Error) -> Self {
        Failure::Io(Box::new(err))
    }
}

fn parse_args() -> Result<Args, Failure> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut addr = "127.0.0.1:47824".to_string();
    let mut socket = None;
    let mut timeout = Duration::from_secs(5);
    let mut instance = "roomctl".to_string();
    let mut field = None;
    let mut pretty = false;
    let mut op: Option<String> = None;
    let mut admin_op = None;
    let mut name = None;
    let mut code = None;
    let mut token = None;

    fn take(argv: &[String], index: &mut usize, label: &str) -> Result<String, Failure> {
        *index += 1;
        argv.get(*index)
            .cloned()
            .ok_or_else(|| Failure::Usage(format!("{label} requires a value")))
    }

    let mut index = 0;
    while index < argv.len() {
        let arg = argv[index].as_str();
        match arg {
            "--addr" => addr = take(&argv, &mut index, "--addr")?,
            "--socket" => socket = Some(PathBuf::from(take(&argv, &mut index, "--socket")?)),
            "--timeout" => {
                let secs: u64 = take(&argv, &mut index, "--timeout")?
                    .parse()
                    .map_err(|_| Failure::Usage("--timeout must be seconds".into()))?;
                timeout = Duration::from_secs(secs.max(1));
            }
            "--instance" => instance = take(&argv, &mut index, "--instance")?,
            "--field" => field = Some(take(&argv, &mut index, "--field")?),
            "--pretty" => pretty = true,
            "--name" => name = Some(take(&argv, &mut index, "--name")?),
            "--code" => code = Some(take(&argv, &mut index, "--code")?),
            "--token" => token = Some(take(&argv, &mut index, "--token")?),
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other if other.starts_with('-') => {
                return Err(Failure::Usage(format!("unknown option {other}")));
            }
            other => {
                if op.as_deref() == Some("admin") && admin_op.is_none() {
                    admin_op = Some(other.to_string());
                } else if op.is_some() {
                    return Err(Failure::Usage(format!("unexpected argument {other}")));
                } else {
                    op = Some(other.to_string());
                }
            }
        }
        index += 1;
    }

    let op = op.ok_or_else(|| Failure::Usage("missing operation".into()))?;
    match op.as_str() {
        "admin" => {
            if socket.is_none() {
                return Err(Failure::Usage("admin requires --socket".into()));
            }
            match admin_op.as_deref() {
                Some("ping" | "stats" | "dump") => {}
                _ => {
                    return Err(Failure::Usage("admin requires ping|stats|dump".into()));
                }
            }
        }
        "create" if name.is_none() => {
            return Err(Failure::Usage("create requires --name".into()));
        }
        "join" if code.is_none() => {
            return Err(Failure::Usage("join requires --code".into()));
        }
        "join" if name.is_none() && token.is_none() => {
            return Err(Failure::Usage("join requires --name or --token".into()));
        }
        "state" | "leave" if code.is_none() || token.is_none() => {
            return Err(Failure::Usage(format!("{op} requires --code and --token")));
        }
        _ => {}
    }

    Ok(Args {
        addr,
        socket,
        timeout,
        instance,
        field,
        pretty,
        op,
        admin_op,
        name,
        code,
        token,
    })
}

fn run() -> Result<(), Failure> {
    let args = parse_args()?;
    if args.op == "admin" {
        return admin_command(&args);
    }
    let mut stream = TcpStream::connect(&args.addr)?;
    stream.set_read_timeout(Some(args.timeout))?;
    stream.set_write_timeout(Some(args.timeout))?;
    stream.set_nodelay(true)?;
    let mut reader = BufReader::new(stream.try_clone()?);

    write_frame(
        &mut stream,
        &json!({
            "op": "hello",
            "data": {
                "proto": PROTOCOL,
                "client": {
                    "name": "roomctl",
                    "version": env!("CARGO_PKG_VERSION"),
                    "instance": args.instance,
                }
            }
        }),
    )?;
    let _welcome = read_until(&mut reader, |value| value["op"] == "welcome")?;

    let data = match args.op.as_str() {
        "create" => json!({"player": {"name": args.name.clone().unwrap_or_default()}}),
        "join" => {
            let mut data = json!({"code": args.code.clone().unwrap_or_default()});
            if let Some(name) = &args.name {
                data["player"] = json!({"name": name});
            }
            if let Some(token) = &args.token {
                data["token"] = json!(token);
            }
            data
        }
        "state" | "leave" => json!({
            "code": args.code.clone().unwrap_or_default(),
            "token": args.token.clone().unwrap_or_default(),
        }),
        "ping" => json!({}),
        other => return Err(Failure::Usage(format!("unknown operation {other}"))),
    };

    write_frame(&mut stream, &json!({"id": 1, "op": args.op, "data": data}))?;
    let reply = read_until(&mut reader, |value| {
        value["re"] == 1 || value["op"] == "error" || value["op"] == "ok"
    })?;

    if reply["op"] == "error" {
        return Err(Failure::Protocol(reply));
    }

    print_value(reply, &args)
}

fn print_value(value: Value, args: &Args) -> Result<(), Failure> {
    let output = match &args.field {
        Some(pointer) => value.pointer(pointer).cloned().unwrap_or(Value::Null),
        None => value,
    };
    if args.pretty {
        println!(
            "{}",
            serde_json::to_string_pretty(&output).unwrap_or_default()
        );
    } else {
        println!("{}", serde_json::to_string(&output).unwrap_or_default());
    }
    Ok(())
}

#[cfg(unix)]
fn admin_command(args: &Args) -> Result<(), Failure> {
    use std::os::unix::net::UnixStream;

    let socket = args
        .socket
        .as_ref()
        .ok_or_else(|| Failure::Usage("admin requires --socket".into()))?;
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(args.timeout))?;
    stream.set_write_timeout(Some(args.timeout))?;
    let request = json!({"op": args.admin_op.clone().unwrap_or_default()});
    let mut line = serde_json::to_vec(&request)
        .map_err(|err| Failure::Usage(format!("encode admin request: {err}")))?;
    line.push(b'\n');
    stream.write_all(&line)?;
    stream.flush()?;
    let mut reader = BufReader::new(stream);
    let mut reply = String::new();
    reader.read_line(&mut reply)?;
    let value: Value = serde_json::from_str(reply.trim_end())
        .map_err(|_| Failure::Usage("admin returned invalid json".into()))?;
    if value["ok"] != true {
        return Err(Failure::Protocol(value));
    }
    print_value(value, args)
}

#[cfg(not(unix))]
fn admin_command(_args: &Args) -> Result<(), Failure> {
    Err(Failure::Usage(
        "admin socket is not supported on this platform".into(),
    ))
}

fn write_frame(stream: &mut TcpStream, value: &Value) -> Result<(), Failure> {
    let mut line = serde_json::to_vec(value).map_err(|err| Failure::Usage(err.to_string()))?;
    line.push(b'\n');
    stream.write_all(&line)?;
    stream.flush()?;
    Ok(())
}

fn read_until(
    reader: &mut BufReader<TcpStream>,
    mut accept: impl FnMut(&Value) -> bool,
) -> Result<Value, Failure> {
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader.read_line(&mut line)?;
        if read == 0 {
            return Err(Failure::Usage("server closed the connection".into()));
        }
        let value: Value = match serde_json::from_str(line.trim_end()) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if accept(&value) {
            return Ok(value);
        }
    }
}
