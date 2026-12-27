//! A tiny Redis server. You don't change this file.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use bytes::{Bytes, BytesMut};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::{Reply, parse_command};

type Data = Arc<Mutex<HashMap<Bytes, Bytes>>>;

/// Starts a server in the background and returns its address.
pub async fn start() -> std::io::Result<SocketAddr> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let data = Data::default();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(serve(stream, data.clone()));
        }
    });
    Ok(addr)
}

async fn serve(mut stream: TcpStream, data: Data) -> std::io::Result<()> {
    let (mut input, mut output) = (BytesMut::new(), BytesMut::new());
    loop {
        loop {
            match parse_command(&mut input) {
                Ok(Some(parts)) => run(&parts, &data).write_to(&mut output),
                Ok(None) => break,
                Err(e) => {
                    // Nobody knows where the next command starts, so hang up.
                    Reply::Error(format!("ERR protocol error: {}", e.0)).write_to(&mut output);
                    return stream.write_all(&output).await;
                }
            }
        }
        stream.write_all(&output).await?;
        output.clear();
        if stream.read_buf(&mut input).await? == 0 {
            return Ok(());
        }
    }
}

fn run(parts: &[Bytes], data: &Data) -> Reply {
    let mut data = data.lock().unwrap();
    let name = parts.first().map(|p| p.to_ascii_uppercase()).unwrap_or_default();
    match (name.as_slice(), &parts[parts.len().min(1)..]) {
        (b"PING", []) => Reply::Simple("PONG"),
        (b"CLIENT", _) => Reply::Simple("OK"),
        (b"GET", [key]) => data.get(key).cloned().map_or(Reply::Nothing, Reply::Text),
        (b"SET", [key, value]) => {
            data.insert(key.clone(), value.clone());
            Reply::Simple("OK")
        }
        (b"DEL", keys) => Reply::Number(keys.iter().filter(|k| data.remove(*k).is_some()).count() as i64),
        (b"INCR", [key]) => {
            let old = data.get(key).map_or(Some(0), |v| std::str::from_utf8(v).ok()?.parse::<i64>().ok());
            match old.and_then(|n| n.checked_add(1)) {
                Some(n) => {
                    data.insert(key.clone(), n.to_string().into());
                    Reply::Number(n)
                }
                None => Reply::Error("ERR value is not an integer or out of range".into()),
            }
        }
        _ => Reply::Error(format!("ERR unknown command {:?}", String::from_utf8_lossy(&name))),
    }
}
