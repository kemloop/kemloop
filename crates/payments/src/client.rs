//! What an app does with its wallets, through a node that keeps the chain.

use std::future::Future;

use pq_crypto::{Address, IdentityKey};

use crate::api::{About, Answer, Question, Rewards, WalletState};
use crate::tx::{self, Action};

/// The chain's code for a transaction that names an old [`tx::AccountState`].
const WRONG_SEQUENCE: &str = "sdk/32";

/// Errors of these operations.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PayError {
    /// The node did not answer, or its chain is not ready.
    #[error("the chain did not answer: {0}")]
    NoAnswer(String),
    /// The chain refused it.
    #[error("the chain refused it: {code} {reason}")]
    Refused {
        /// The chain's code, such as `sdk/5`.
        code: String,
        /// Its description in English; may be empty.
        reason: String,
    },
    /// The transaction was sent, but nobody said whether the chain has it. It can
    /// still arrive: paying again could pay twice.
    #[error("the chain did not confirm it: {0}")]
    Unconfirmed(String),
    /// The wallet has less than the amount.
    #[error("the wallet does not have enough")]
    NotEnough,
}

/// Carries a question to the node that keeps the chain.
pub trait Ask: Sync {
    /// Asks; the error says why there was no answer.
    fn ask(&self, question: Question) -> impl Future<Output = Result<Answer, String>> + Send;
}

async fn ask(to: &impl Ask, question: Question) -> Result<Answer, PayError> {
    match to.ask(question).await.map_err(PayError::NoAnswer)? {
        Answer::NotNow => Err(PayError::NoAnswer("it is not ready".into())),
        Answer::Refused { code, reason } => Err(PayError::Refused { code, reason }),
        other => Ok(other),
    }
}

fn unexpected<T>(_: Answer) -> Result<T, PayError> {
    Err(PayError::NoAnswer("unexpected answer".into()))
}

/// Which chain the node keeps.
pub async fn about(to: &impl Ask) -> Result<About, PayError> {
    match ask(to, Question::About).await? {
        Answer::About(a) => Ok(a),
        other => unexpected(other),
    }
}

/// What a wallet has.
pub async fn wallet(to: &impl Ask, address: &Address) -> Result<WalletState, PayError> {
    let address = address.to_string();
    match ask(to, Question::Wallet { address }).await? {
        Answer::Wallet(w) => Ok(w),
        other => unexpected(other),
    }
}

/// The state of the rewards.
pub async fn rewards(to: &impl Ask, address: &Address) -> Result<Rewards, PayError> {
    let address = address.to_string();
    match ask(to, Question::Rewards { address }).await? {
        Answer::Rewards(r) => Ok(r),
        other => unexpected(other),
    }
}

/// Asks for test coins. Returns the transaction's id.
pub async fn test_coins(to: &impl Ask, address: &Address) -> Result<String, PayError> {
    let address = address.to_string();
    match ask(to, Question::TestCoins { address }).await? {
        Answer::Done { hash } => Ok(hash),
        other => unexpected(other),
    }
}

/// Signs an action with a wallet's key on `chain` and waits until the chain has it.
/// Returns the transaction's id.
pub async fn send(
    to: &impl Ask,
    chain: &str,
    key: &IdentityKey,
    action: &Action,
    now: u64,
) -> Result<String, PayError> {
    let me = key.verifying_key().address();
    let mut again = true;
    loop {
        let state = wallet(to, &me).await?;
        let Some(account) = state.account else {
            return Err(PayError::NotEnough);
        };
        if matches!(action, Action::Pay { amount, .. } if *amount > state.balance) {
            return Err(PayError::NotEnough);
        }
        let tx = tx::sign(key, chain, account, action, now)
            .map_err(|e| PayError::NoAnswer(e.to_string()))?;
        let tx = hex::encode(tx);
        match ask(to, Question::Submit { tx }).await {
            Ok(Answer::Done { hash }) => return Ok(hash),
            Ok(_) => return Err(PayError::Unconfirmed("unexpected answer".into())),
            // Another transaction of this wallet was on its way. This one did not enter.
            Err(PayError::Refused { code, .. }) if code == WRONG_SEQUENCE && again => again = false,
            Err(PayError::NoAnswer(why)) => return Err(PayError::Unconfirmed(why)),
            Err(e) => return Err(e),
        }
    }
}

/// Reports that this wallet's node is on, once per period. Returns the state of
/// the rewards. A new wallet asks for test coins first: until it receives
/// something, the chain does not know it.
pub async fn report(
    to: &impl Ask,
    chain: &str,
    key: &IdentityKey,
    now: u64,
) -> Result<Rewards, PayError> {
    let me = key.verifying_key().address();
    let mut state = rewards(to, &me).await?;
    if !state.reported {
        if wallet(to, &me).await?.account.is_none() {
            test_coins(to, &me).await?;
        }
        let action = Action::Report {
            period: state.period,
        };
        send(to, chain, key, &action, now).await?;
        state.reported = true;
    }
    Ok(state)
}
