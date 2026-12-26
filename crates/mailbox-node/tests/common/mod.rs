//! The public services of `spec/05` §9 in small, for tests on one computer.

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};

use iroh_relay::server::{RelayConfig, Server, ServerConfig};
use mailbox_node::Bridges;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

type Records = Arc<Mutex<HashMap<String, Vec<u8>>>>;

/// A minimal pkarr relay: keeps the last record PUT under each path.
async fn serve_directory(mut s: TcpStream, records: Records) -> std::io::Result<()> {
    loop {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(s.read_u8().await?);
        }
        let head = String::from_utf8_lossy(&head).to_lowercase();
        let mut words = head.split_whitespace();
        let (method, path) = (words.next().unwrap(), words.next().unwrap().to_owned());
        let len = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .map_or(0, |v| v.trim().parse().unwrap());
        let mut body = vec![0; len];
        s.read_exact(&mut body).await?;
        let (status, answer) = if method == "put" {
            records.lock().unwrap().insert(path, body);
            ("204 No Content", Vec::new())
        } else {
            match records.lock().unwrap().get(&path) {
                Some(r) => ("200 OK", r.clone()),
                None => ("404 Not Found", Vec::new()),
            }
        };
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n",
            answer.len()
        );
        s.write_all(head.as_bytes()).await?;
        s.write_all(&answer).await?;
    }
}

/// A bridge and its directory on this computer.
pub async fn bridges() -> (Bridges, Server) {
    let mut config = ServerConfig::default();
    config.relay = Some(RelayConfig::new((Ipv4Addr::LOCALHOST, 0)));
    let relay = Server::spawn(config).await.unwrap();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let directory = format!(
        "http://localhost:{}/pkarr",
        listener.local_addr().unwrap().port()
    );
    let records = Records::default();
    tokio::spawn(async move {
        while let Ok((s, _)) = listener.accept().await {
            tokio::spawn(serve_directory(s, records.clone()));
        }
    });
    let relays = vec![format!("http://{}", relay.http_addr().unwrap())];
    let bridges = Bridges {
        relays,
        directory,
        network: None,
    };
    (bridges, relay)
}
