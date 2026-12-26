//! Questions to the chain's RPC server on this same computer.

use std::io;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::api::Entry;
use crate::tx::{self, AccountState};
use crate::wire::{Message, Writer};

const TIMEOUT: Duration = Duration::from_secs(10);
/// Largest answer read.
const MAX_ANSWER: u64 = 16 * 1024 * 1024;

/// The server listens only on this computer.
#[derive(Clone, Copy)]
pub(crate) struct Rpc {
    pub port: u16,
}

/// How the chain took a transaction.
pub(crate) enum Outcome {
    Done { hash: String },
    Refused { code: String, reason: String },
}

fn bad(what: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_string())
}

fn number(v: &Value) -> u64 {
    v.as_u64()
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        .unwrap_or(0)
}

/// The fixed description at the end of a chain error ("detail: detail:
/// description"), or nothing if it does not look like plain words: the rest can
/// hold wallets and amounts.
pub(crate) fn plain_reason(log: &str) -> String {
    let text = log.rsplit(": ").next().unwrap_or_default().trim();
    let plain = text.len() <= 80
        && text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-')
        && text
            .split(' ')
            .all(|w| w.len() <= 20 && w.chars().filter(char::is_ascii_digit).count() < 3);
    if plain { text } else { "" }.to_owned()
}

impl Rpc {
    async fn call(&self, method: &str, params: Value) -> io::Result<Value> {
        tokio::time::timeout(TIMEOUT, self.exchange(method, params))
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
    }

    async fn exchange(&self, method: &str, params: Value) -> io::Result<Value> {
        let body =
            json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        let mut s = TcpStream::connect(("127.0.0.1", self.port)).await?;
        // HTTP/1.0: the answer ends when the connection closes, never in chunks.
        let head = format!(
            "POST / HTTP/1.0\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            body.len()
        );
        s.write_all(head.as_bytes()).await?;
        s.write_all(body.as_bytes()).await?;
        let mut raw = Vec::new();
        s.take(MAX_ANSWER).read_to_end(&mut raw).await?;
        let start = raw
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or_else(|| bad("no HTTP answer"))?;
        let mut answer: Value = serde_json::from_slice(&raw[start + 4..]).map_err(bad)?;
        if let Some(e) = answer.get("error") {
            return Err(bad(e));
        }
        Ok(answer["result"].take())
    }

    /// The chain's id and its last block.
    pub async fn status(&self) -> io::Result<(String, u64)> {
        let s = self.call("status", json!({})).await?;
        let chain = s["node_info"]["network"].as_str().unwrap_or_default();
        Ok((
            chain.to_owned(),
            number(&s["sync_info"]["latest_block_height"]),
        ))
    }

    /// Asks a module; `None` if it does not know what was asked for.
    pub async fn query(&self, path: &str, request: Writer) -> io::Result<Option<Vec<u8>>> {
        let params = json!({"path": path, "data": hex::encode(request.0), "prove": false});
        let r = &self.call("abci_query", params).await?["response"];
        if number(&r["code"]) != 0 {
            return Ok(None);
        }
        STANDARD
            .decode(r["value"].as_str().unwrap_or_default())
            .map(Some)
            .map_err(bad)
    }

    pub async fn balance(&self, address: &str) -> io::Result<u64> {
        let q = Writer::default().bytes(1, address).bytes(2, crate::DENOM);
        let raw = self
            .query("/cosmos.bank.v1beta1.Query/Balance", q)
            .await?
            .ok_or_else(|| bad("no balance"))?;
        let coin = Message::read(&raw).map(|m| m.bytes(1).to_vec());
        let amount = coin.as_deref().and_then(Message::read).map(|c| c.text(2));
        Ok(amount.and_then(|a| a.parse().ok()).unwrap_or(0))
    }

    pub async fn account(&self, address: &str) -> io::Result<Option<AccountState>> {
        let q = Writer::default().bytes(1, address);
        let Some(raw) = self.query("/cosmos.auth.v1beta1.Query/Account", q).await? else {
            return Ok(None);
        };
        // QueryAccountResponse { Any { type_url, BaseAccount } }
        let read = |b: &[u8]| -> Option<AccountState> {
            let any = Message::read(Message::read(b)?.bytes(1))?;
            let account = Message::read(any.bytes(2))?;
            Some(AccountState {
                number: account.number(3),
                sequence: account.number(4),
            })
        };
        read(&raw).map(Some).ok_or_else(|| bad("bad account"))
    }

    /// Sends a transaction and waits for the block that has it.
    pub async fn submit(&self, tx: &[u8]) -> io::Result<Outcome> {
        let refused = |r: &Value| {
            let code = number(&r["code"]);
            (code != 0).then(|| Outcome::Refused {
                code: format!("{}/{code}", r["codespace"].as_str().unwrap_or_default()),
                reason: plain_reason(r["log"].as_str().unwrap_or_default()),
            })
        };
        let r = self
            .call("broadcast_tx_sync", json!({"tx": STANDARD.encode(tx)}))
            .await?;
        if let Some(no) = refused(&r) {
            return Ok(no);
        }
        let hash = tx::hash(tx);
        let raw = hex::decode(&hash).map_err(bad)?;
        for _ in 0..30 {
            tokio::time::sleep(Duration::from_millis(600)).await;
            // An error until a block has it.
            if let Ok(r) = self
                .call("tx", json!({"hash": STANDARD.encode(&raw), "prove": false}))
                .await
            {
                return Ok(refused(&r["tx_result"]).unwrap_or(Outcome::Done { hash }));
            }
        }
        Err(io::ErrorKind::TimedOut.into())
    }

    /// The last payments in which a wallet pays or receives, newest first.
    pub async fn payments(&self, address: &str, limit: usize) -> io::Result<Vec<Entry>> {
        // The address goes into a search expression.
        if !address.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(bad("not an address"));
        }
        let mut found: Vec<(u64, Entry)> = Vec::new();
        for query in [
            format!("message.sender='{address}' AND message.action='/cosmos.bank.v1beta1.MsgSend'"),
            format!("transfer.recipient='{address}'"),
        ] {
            let params = json!({"query": query, "prove": false, "page": "1",
                "per_page": limit.to_string(), "order_by": "desc"});
            let r = self.call("tx_search", params).await?;
            for t in r["txs"].as_array().into_iter().flatten() {
                let hash = t["hash"].as_str().unwrap_or_default();
                if found.iter().any(|(_, e)| e.hash == hash) {
                    continue;
                }
                let raw = STANDARD.decode(t["tx"].as_str().unwrap_or_default());
                let Some((payments, at)) = raw.ok().and_then(|b| tx::read_payments(&b)) else {
                    continue;
                };
                for p in payments
                    .into_iter()
                    .filter(|p| p.from == address || p.to == address)
                {
                    found.push((
                        number(&t["height"]),
                        Entry {
                            hash: hash.to_owned(),
                            at,
                            from: p.from,
                            to: p.to,
                            amount: p.amount,
                            ok: number(&t["tx_result"]["code"]) == 0,
                        },
                    ));
                }
            }
        }
        found.sort_by_key(|(height, e)| std::cmp::Reverse((*height, e.at)));
        found.truncate(limit);
        Ok(found.into_iter().map(|(_, e)| e).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_hold_no_wallets_or_amounts() {
        let log = "failed to execute message; message index: 0: spendable balance 5utkem is smaller than 9utkem: insufficient funds";
        assert_eq!(plain_reason(log), "insufficient funds");
        assert_eq!(
            plain_reason("to kem17zhell3nujgldsevqsrxksg93sahjj6jen2uw0"),
            ""
        );
        assert_eq!(plain_reason("paid: 123456"), "");
        assert_eq!(plain_reason(""), "");
    }
}
