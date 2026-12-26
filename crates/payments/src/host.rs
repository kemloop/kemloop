//! Runs the test chain on this computer: starts the program `kemloopd`, keeps it
//! running, answers the questions of [`crate::api`] and keeps a list of the
//! errors.

use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use pq_crypto::{Address, IdentityKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{oneshot, Mutex as AsyncMutex, Semaphore};
use tokio::task::JoinHandle;

use crate::api::{About, Answer, Question, Rewards, MAX_QUESTION};
use crate::client::{self, Ask, PayError};
use crate::rpc::{plain_reason, Outcome, Rpc};
use crate::tx::Action;
use crate::wire::{Message, Writer};
use crate::GIFT;

/// The program's file name.
pub const PROGRAM: &str = if cfg!(windows) {
    "kemloopd.exe"
} else {
    "kemloopd"
};
/// A wallet with this much or more gets no test coins.
const ENOUGH: u64 = GIFT / 10;
/// Gifts of test coins per hour, to all wallets together.
const GIFTS_PER_HOUR: usize = 60;
/// Payments listed for a wallet.
const LISTED: usize = 50;
/// Questions answered at the same time.
const AT_ONCE: usize = 32;
/// Different errors kept.
const MAX_ERRORS: usize = 200;
const HOUR: Duration = Duration::from_secs(3600);

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Where an error of the test chain came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The chain refused a transaction.
    Transaction,
    /// Test coins could not be given.
    TestCoins,
    /// The program itself: it stopped, or wrote an error.
    Program,
}

/// An error of the test chain. It names no wallets, amounts or places.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainError {
    /// The last time it happened, Unix seconds.
    pub at: u64,
    /// Where it came from.
    pub source: Source,
    /// The chain's code, such as `sdk/5`; may be empty.
    pub code: String,
    /// What happened, in English.
    pub reason: String,
    /// How many times.
    pub count: u32,
}

/// The list of errors, in `<dir>/errors.json`, the newest last.
struct Errors {
    path: PathBuf,
    list: Vec<ChainError>,
}

impl Errors {
    fn open(dir: &Path) -> Self {
        let path = dir.join("errors.json");
        let list = fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self { path, list }
    }

    fn add(&mut self, source: Source, code: &str, reason: &str) {
        let same = |e: &ChainError| e.source == source && e.code == code && e.reason == reason;
        let before = self.list.iter().position(same).map(|i| self.list.remove(i));
        self.list.push(ChainError {
            at: now(),
            source,
            code: code.to_owned(),
            reason: reason.to_owned(),
            count: before.map_or(0, |e| e.count).saturating_add(1),
        });
        if self.list.len() > MAX_ERRORS {
            self.list.remove(0);
        }
        self.save();
    }

    /// Losing this list is not worth stopping for.
    fn save(&self) {
        if let Ok(bytes) = serde_json::to_vec(&self.list) {
            let _ = fs::write(&self.path, bytes);
        }
    }
}

struct Inner {
    rpc: Rpc,
    operator: IdentityKey,
    errors: Mutex<Errors>,
    /// When test coins were given in the last hour. The lock is held while giving
    /// them, because the operator's transactions go one after the other.
    gifts: AsyncMutex<VecDeque<Instant>>,
    slots: Semaphore,
}

/// The test chain of this computer. It stops when this is dropped.
pub struct Host {
    inner: Arc<Inner>,
    stop: oneshot::Sender<()>,
    watch: JoinHandle<()>,
}

/// Answers questions about the chain; cheap to clone.
#[derive(Clone)]
pub struct Keeper(Arc<Inner>);

impl Host {
    /// Prepares the chain in `dir` if there is none, and starts it with `program`.
    /// Must be called inside a Tokio runtime. The chain answers a few seconds later.
    pub async fn start(program: &Path, dir: &Path) -> io::Result<Self> {
        Self::start_with(program, dir, &[]).await
    }

    /// Like [`Host::start`], with more arguments for `kemloopd init-test-chain`.
    pub async fn start_with(program: &Path, dir: &Path, init: &[&str]) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let made = command(program)
            .arg("init-test-chain")
            .arg("--home")
            .arg(dir)
            .args(init)
            .stdin(Stdio::null())
            .output()
            .await?;
        if !made.status.success() {
            let text = String::from_utf8_lossy(&made.stderr);
            let last = text.lines().rfind(|l| !l.trim().is_empty());
            return Err(io::Error::other(last.unwrap_or("it stopped").to_owned()));
        }
        let seed = fs::read_to_string(dir.join("operator.seed"))?;
        let seed: [u8; 32] = hex::decode(seed.trim())
            .ok()
            .and_then(|b| b.try_into().ok())
            .ok_or_else(|| io::Error::other("the operator's key is damaged"))?;
        // Any free port: this process is the only one that needs it.
        let port = std::net::TcpListener::bind(("127.0.0.1", 0))?
            .local_addr()?
            .port();
        let inner = Arc::new(Inner {
            rpc: Rpc { port },
            operator: IdentityKey::from_seed(&seed),
            errors: Mutex::new(Errors::open(dir)),
            gifts: AsyncMutex::default(),
            slots: Semaphore::new(AT_ONCE),
        });
        let child = run(program, dir, port)?;
        let (stop, stopped) = oneshot::channel();
        let watch = tokio::spawn(watch(
            inner.clone(),
            program.to_owned(),
            dir.to_owned(),
            child,
            stopped,
        ));
        Ok(Self { inner, stop, watch })
    }

    /// Stops the chain and waits until its program has ended, at most some seconds.
    pub async fn stop(self) {
        drop(self.stop);
        let _ = self.watch.await;
    }

    /// Answers questions about this chain.
    pub fn keeper(&self) -> Keeper {
        Keeper(self.inner.clone())
    }

    /// The port of the RPC server, which only this computer can reach.
    pub fn rpc_port(&self) -> u16 {
        self.inner.rpc.port
    }

    /// The errors so far, the newest first.
    pub fn errors(&self) -> Vec<ChainError> {
        let mut list = self.inner.errors().list.clone();
        list.reverse();
        list
    }

    /// Deletes the list of errors.
    pub fn clear_errors(&self) {
        let mut errors = self.inner.errors();
        errors.list.clear();
        errors.save();
    }
}

fn command(program: &Path) -> Command {
    let mut c = Command::new(program);
    // CREATE_NO_WINDOW: no console window appears next to the app.
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    c.kill_on_drop(true);
    c
}

fn run(program: &Path, dir: &Path, port: u16) -> io::Result<Child> {
    command(program)
        .args(["start", "--with-parent", "--log_format", "json"])
        .args(["--log_level", "error", "--home"])
        .arg(dir)
        .arg("--rpc.laddr")
        .arg(format!("tcp://127.0.0.1:{port}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
}

/// Notes the errors that the program writes, starts it again if it ends, and
/// closes it when asked.
async fn watch(
    inner: Arc<Inner>,
    program: PathBuf,
    dir: PathBuf,
    mut child: Child,
    mut stopped: oneshot::Receiver<()>,
) {
    loop {
        let started = Instant::now();
        // Waiting for a child closes its standard input, which would end it.
        let input = child.stdin.take();
        if let Some(out) = child.stdout.take() {
            let inner = inner.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(out).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let Ok(entry) = serde_json::from_str::<Value>(&line) else {
                        continue;
                    };
                    let text = |k: &str| entry[k].as_str().unwrap_or_default();
                    // The message is fixed text; the rest can hold anything.
                    let what = plain_reason(text("message"));
                    let why = plain_reason(text("err"));
                    let reason = [what, why]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join(": ");
                    if !reason.is_empty() {
                        inner.errors().add(Source::Program, "", &reason);
                    }
                }
            });
        }
        tokio::select! {
            _ = &mut stopped => {
                // It closes its files and ends when its standard input closes.
                drop(input);
                let _ = tokio::time::timeout(Duration::from_secs(8), child.wait()).await;
                return;
            }
            _ = child.wait() => {}
        }
        inner.errors().add(
            Source::Program,
            "",
            "the chain stopped and was started again",
        );
        loop {
            let wait = if started.elapsed() > Duration::from_secs(60) {
                1
            } else {
                20
            };
            tokio::select! {
                _ = &mut stopped => return,
                () = tokio::time::sleep(Duration::from_secs(wait)) => {}
            }
            if let Ok(c) = run(&program, &dir, inner.rpc.port) {
                child = c;
                break;
            }
        }
    }
}

impl Inner {
    fn errors(&self) -> MutexGuard<'_, Errors> {
        self.errors.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn reply(&self, question: Question) -> io::Result<Answer> {
        Ok(match question {
            Question::About => {
                let (chain, height) = self.rpc.status().await?;
                if height == 0 {
                    return Ok(Answer::NotNow);
                }
                Answer::About(About {
                    chain,
                    height,
                    operator: self.operator.verifying_key().address().to_string(),
                })
            }
            Question::Wallet { address } => Answer::Wallet(crate::api::WalletState {
                balance: self.rpc.balance(&address).await?,
                account: self.rpc.account(&address).await?,
            }),
            Question::Payments { address } => {
                Answer::Payments(self.rpc.payments(&address, LISTED).await?)
            }
            Question::Submit { tx } => {
                let Ok(tx) = hex::decode(tx) else {
                    return Ok(refused("not a transaction"));
                };
                self.submit(&tx, Source::Transaction).await?
            }
            Question::Rewards { address } => Answer::Rewards(self.rewards(&address).await?),
            Question::TestCoins { address } => self.give(&address).await?,
        })
    }

    async fn submit(&self, tx: &[u8], source: Source) -> io::Result<Answer> {
        Ok(match self.rpc.submit(tx).await? {
            Outcome::Done { hash } => Answer::Done { hash },
            Outcome::Refused { code, reason } => {
                self.errors().add(source, &code, &reason);
                Answer::Refused { code, reason }
            }
        })
    }

    async fn rewards(&self, address: &str) -> io::Result<Rewards> {
        let raw = self
            .rpc
            .query(
                "/kemloop.rewards.v1.Query/Status",
                Writer::default().bytes(1, address),
            )
            .await?;
        let read = |b: &[u8]| -> Option<Rewards> {
            let r = Message::read(b)?;
            let params = Message::read(r.bytes(1))?;
            let state = Message::read(r.bytes(2))?;
            let last = Message::read(r.all(3).next().unwrap_or_default())?;
            Some(Rewards {
                period: state.number(1),
                period_seconds: params.number(2),
                price: state.number(3),
                start_price: params.number(8),
                wanted: state.number(4),
                nodes: last.number(3),
                usage: last.number(5) as u32,
                fund: r.number(4),
                earned: r.number(6),
                reported: r.number(7) != 0,
            })
        };
        raw.as_deref()
            .and_then(read)
            .ok_or_else(|| io::Error::other("no rewards"))
    }

    async fn give(&self, address: &str) -> io::Result<Answer> {
        let Ok(to) = address.parse::<Address>() else {
            return Ok(refused("not a wallet"));
        };
        let mut gifts = self.gifts.lock().await;
        while gifts.front().is_some_and(|t| t.elapsed() > HOUR) {
            gifts.pop_front();
        }
        if self.rpc.balance(address).await? >= ENOUGH {
            return Ok(refused("this wallet still has test coins"));
        }
        if gifts.len() >= GIFTS_PER_HOUR {
            self.errors()
                .add(Source::TestCoins, "", "too many this hour");
            return Ok(refused("too many this hour"));
        }
        gifts.push_back(Instant::now());
        self.operate(Action::Pay { to, amount: GIFT }, Source::TestCoins)
            .await
    }

    /// Sends a transaction of the operator.
    async fn operate(&self, action: Action, source: Source) -> io::Result<Answer> {
        let (chain, _) = self.rpc.status().await?;
        let me = self.operator.verifying_key().address().to_string();
        let account = self.rpc.account(&me).await?;
        let account = account.ok_or_else(|| io::Error::other("no operator"))?;
        let tx = crate::tx::sign(&self.operator, &chain, account, &action, now())
            .map_err(io::Error::other)?;
        self.submit(&tx, source).await
    }
}

fn refused(reason: &str) -> Answer {
    Answer::Refused {
        code: String::new(),
        reason: reason.into(),
    }
}

impl Keeper {
    /// Answers an encoded question.
    pub async fn answer(&self, question: &[u8]) -> Vec<u8> {
        let answer = if question.len() > MAX_QUESTION {
            refused("too large")
        } else {
            match serde_json::from_slice(question) {
                Ok(q) => self.reply(q).await,
                Err(_) => refused("unknown question"),
            }
        };
        serde_json::to_vec(&answer).unwrap_or_default()
    }

    async fn reply(&self, question: Question) -> Answer {
        let Ok(_slot) = self.0.slots.try_acquire() else {
            return Answer::NotNow;
        };
        self.0.reply(question).await.unwrap_or(Answer::NotNow)
    }

    /// Says how many nodes the network needs, to see how the reward changes.
    pub async fn set_wanted(&self, wanted: u64) -> Result<(), PayError> {
        let _one = self.0.gifts.lock().await;
        match self
            .0
            .operate(Action::SetWanted { wanted }, Source::Transaction)
            .await
        {
            Ok(Answer::Done { .. }) => Ok(()),
            Ok(Answer::Refused { code, reason }) => Err(PayError::Refused { code, reason }),
            Ok(_) => Err(PayError::NoAnswer("unexpected answer".into())),
            Err(e) => Err(PayError::NoAnswer(e.to_string())),
        }
    }

    /// Waits until the chain answers, at most `limit`.
    pub async fn ready(&self, limit: Duration) -> Result<About, PayError> {
        let end = Instant::now() + limit;
        loop {
            match client::about(self).await {
                Err(_) if Instant::now() < end => {
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
                result => return result,
            }
        }
    }
}

impl Ask for Keeper {
    async fn ask(&self, question: Question) -> Result<Answer, String> {
        Ok(self.reply(question).await)
    }
}
