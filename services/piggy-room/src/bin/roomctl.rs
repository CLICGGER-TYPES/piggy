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
                     \x20       roomctl [--socket PATH] admin <command> [options]\n\n\
                     admin commands:\n\
                     \x20 ping | stats | dump\n\
                     \x20 kick --room CODE --player ID\n\
                     \x20 ban [--scope global|room] [--room CODE] --player ID [--duration 30m]\n\
                     \x20 unban --id BAN_ID | list-bans\n\
                     \x20 whitelist on|off|list\n\
                     \x20 whitelist add --player ID | whitelist remove --id WL_ID\n\n\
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
    admin_sub: Option<String>,
    name: Option<String>,
    code: Option<String>,
    token: Option<String>,
    room: Option<String>,
    player: Option<String>,
    ban_id: Option<String>,
    scope: String,
    duration_secs: Option<i64>,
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

#[derive(Debug)]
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
    let mut admin_sub = None;
    let mut name = None;
    let mut code = None;
    let mut token = None;
    let mut room = None;
    let mut player = None;
    let mut ban_id = None;
    let mut scope = "global".to_string();
    let mut duration_secs = None;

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
            "--room" => room = Some(take(&argv, &mut index, "--room")?),
            "--player" => player = Some(take(&argv, &mut index, "--player")?),
            "--id" => ban_id = Some(take(&argv, &mut index, "--id")?),
            "--scope" => scope = take(&argv, &mut index, "--scope")?,
            "--global" => scope = "global".to_string(),
            "--duration" => {
                let raw = take(&argv, &mut index, "--duration")?;
                duration_secs = Some(parse_duration_secs(&raw)?);
            }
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
                } else if op.as_deref() == Some("admin")
                    && admin_op.as_deref() == Some("whitelist")
                    && admin_sub.is_none()
                {
                    admin_sub = Some(other.to_string());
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
                Some("ping" | "stats" | "dump" | "list-bans") => {}
                Some("kick") => {
                    if room.is_none() || player.is_none() {
                        return Err(Failure::Usage(
                            "admin kick requires --room and --player".into(),
                        ));
                    }
                }
                Some("ban") => {
                    if player.is_none() {
                        return Err(Failure::Usage("admin ban requires --player".into()));
                    }
                    if scope == "room" && room.is_none() {
                        return Err(Failure::Usage(
                            "admin ban --scope room requires --room".into(),
                        ));
                    }
                }
                Some("unban") => {
                    if ban_id.is_none() {
                        return Err(Failure::Usage("admin unban requires --id".into()));
                    }
                }
                Some("whitelist") => match admin_sub.as_deref() {
                    Some("on" | "off" | "list") => {}
                    Some("add") => {
                        if player.is_none() {
                            return Err(Failure::Usage(
                                "admin whitelist add requires --player".into(),
                            ));
                        }
                    }
                    Some("remove") => {
                        if ban_id.is_none() {
                            return Err(Failure::Usage(
                                "admin whitelist remove requires --id".into(),
                            ));
                        }
                    }
                    _ => {
                        return Err(Failure::Usage(
                            "admin whitelist requires on|off|add|remove|list".into(),
                        ));
                    }
                },
                _ => {
                    return Err(Failure::Usage(
                        "admin command: ping|stats|dump|kick|ban|unban|list-bans|whitelist".into(),
                    ));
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
        admin_sub,
        name,
        code,
        token,
        room,
        player,
        ban_id,
        scope,
        duration_secs,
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

fn parse_duration_secs(raw: &str) -> Result<i64, Failure> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(Failure::Usage("--duration must not be empty".into()));
    }
    let (number, multiplier) = match raw.chars().last() {
        Some('s') => (&raw[..raw.len() - 1], 1),
        Some('m') => (&raw[..raw.len() - 1], 60),
        Some('h') => (&raw[..raw.len() - 1], 3600),
        Some('d') => (&raw[..raw.len() - 1], 86400),
        _ => (raw, 1),
    };
    let value: i64 = number
        .parse()
        .map_err(|_| Failure::Usage("--duration must be a number with s/m/h/d".into()))?;
    let seconds = value.saturating_mul(multiplier);
    if seconds <= 0 {
        return Err(Failure::Usage("--duration must be positive".into()));
    }
    Ok(seconds)
}

fn admin_request(args: &Args) -> Result<Value, Failure> {
    let command = args
        .admin_op
        .as_deref()
        .ok_or_else(|| Failure::Usage("missing admin command".into()))?;
    let mut request = serde_json::Map::new();
    request.insert("op".to_string(), json!(command));
    match command {
        "ping" | "stats" | "dump" | "list-bans" => {}
        "kick" => {
            request.insert("room".to_string(), json!(args.room));
            request.insert("player".to_string(), json!(args.player));
        }
        "ban" => {
            request.insert("scope".to_string(), json!(args.scope));
            if let Some(room) = &args.room {
                request.insert("room".to_string(), json!(room));
            }
            request.insert("player".to_string(), json!(args.player));
            if let Some(duration) = args.duration_secs {
                request.insert("duration_secs".to_string(), json!(duration));
            }
        }
        "unban" => {
            request.insert("id".to_string(), json!(args.ban_id));
        }
        "whitelist" => {
            let action = args
                .admin_sub
                .as_deref()
                .ok_or_else(|| Failure::Usage("whitelist action required".into()))?;
            request.insert("action".to_string(), json!(action));
            match action {
                "add" => {
                    request.insert("player".to_string(), json!(args.player));
                }
                "remove" => {
                    request.insert("id".to_string(), json!(args.ban_id));
                }
                _ => {}
            }
        }
        other => {
            return Err(Failure::Usage(format!("unknown admin command {other}")));
        }
    }
    Ok(Value::Object(request))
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
    let request = admin_request(args)?;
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
fn admin_command(args: &Args) -> Result<(), Failure> {
    let request = admin_request(args)?;
    let socket = args
        .socket
        .as_ref()
        .ok_or_else(|| Failure::Usage("admin requires --socket".into()))?;
    Err(Failure::Usage(format!(
        "Cannot send {} to {}. Unix sockets are unavailable on this platform. Use the web admin interface.",
        request["op"],
        socket.display()
    )))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(command: &str) -> Args {
        Args {
            addr: "127.0.0.1:47824".to_string(),
            socket: Some(PathBuf::from("/tmp/a.sock")),
            timeout: Duration::from_secs(1),
            instance: "test".to_string(),
            field: None,
            pretty: false,
            op: "admin".to_string(),
            admin_op: Some(command.to_string()),
            admin_sub: None,
            name: None,
            code: None,
            token: None,
            room: None,
            player: None,
            ban_id: None,
            scope: "global".to_string(),
            duration_secs: None,
        }
    }

    #[test]
    fn parses_duration_suffixes() {
        assert_eq!(parse_duration_secs("30").unwrap(), 30);
        assert_eq!(parse_duration_secs("30m").unwrap(), 1800);
        assert_eq!(parse_duration_secs("2h").unwrap(), 7200);
        assert_eq!(parse_duration_secs("7d").unwrap(), 604_800);
        assert!(parse_duration_secs("0").is_err());
        assert!(parse_duration_secs("abc").is_err());
        assert!(parse_duration_secs("1w").is_err());
    }

    #[test]
    fn builds_admin_requests() {
        let mut kick = args("kick");
        kick.room = Some("ABC234".to_string());
        kick.player = Some("00000001".to_string());
        let value = admin_request(&kick).unwrap();
        assert_eq!(value["op"], "kick");
        assert_eq!(value["room"], "ABC234");
        assert_eq!(value["player"], "00000001");

        let mut ban = args("ban");
        ban.scope = "room".to_string();
        ban.room = Some("ABC234".to_string());
        ban.player = Some("乙".to_string());
        ban.duration_secs = Some(1800);
        let value = admin_request(&ban).unwrap();
        assert_eq!(value["scope"], "room");
        assert_eq!(value["duration_secs"], 1800);

        let mut unban = args("unban");
        unban.ban_id = Some("ban-1".to_string());
        assert_eq!(admin_request(&unban).unwrap()["id"], "ban-1");

        let mut whitelist = args("whitelist");
        whitelist.admin_sub = Some("add".to_string());
        whitelist.player = Some("丙".to_string());
        let value = admin_request(&whitelist).unwrap();
        assert_eq!(value["action"], "add");
        assert_eq!(value["player"], "丙");
    }
}
