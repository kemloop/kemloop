//! Reading messages while the app is not on screen (ADR 0019).
//!
//! On Android this runs without Flutter: a service or a job of the system calls
//! [`check`] through `com.kemloop.app.Background`. If Flutter also runs, both
//! are in the same process and share the connection and the locks of `chats.rs`.

use crate::api::chats::{
    list_chats, retry_unsent, send_next, set_network, sync_in_background, SendStep,
};
use crate::api::contacts::{CoreError, ErrorCode};
use crate::api::node::find_nodes;

/// What a [`check`] found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// Messages that arrived now.
    pub new: u32,
    /// Messages nobody has seen yet, those included.
    pub unread: u32,
}

/// Reads new messages of the account in `dir`, and sends what waits, such as
/// the acknowledgements of what arrived. It connects if there is no connection
/// or it was lost, through `nodes`, those of this Wi-Fi and, with `outside`,
/// the global network.
pub fn check(dir: &str, nodes: &[String], outside: bool) -> Result<Found, CoreError> {
    if !crate::api::account::has_account(dir.to_owned()) {
        return Ok(Found::default());
    }
    let arrived = match sync_in_background(dir) {
        Err(e) if matches!(e.code, ErrorCode::Network | ErrorCode::NoNetwork) => {
            connect(dir, nodes, outside)?;
            sync_in_background(dir)?
        }
        other => other?,
    };
    // A failure to send is in the activity log, and the message says so in its
    // chat. It must not hide what arrived.
    while !matches!(
        send_next(dir.to_owned()),
        Ok(SendStep::Idle | SendStep::Waiting) | Err(_)
    ) {}
    let unread = list_chats(dir.to_owned())?.iter().map(|c| c.unread).sum();
    Ok(Found {
        new: arrived.new_messages,
        unread,
    })
}

fn connect(dir: &str, nodes: &[String], outside: bool) -> Result<(), CoreError> {
    let mut all = find_nodes();
    all.extend(
        nodes
            .iter()
            .filter(|n| !all.contains(n))
            .cloned()
            .collect::<Vec<_>>(),
    );
    set_network(dir.to_owned(), all, outside)?;
    // What could not be sent without a connection goes out now.
    retry_unsent(dir.to_owned(), None)
}

/// What `com.kemloop.app.Background` calls.
#[cfg(target_os = "android")]
mod android {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    use jni::objects::{JClass, JString};
    use jni::sys::{jboolean, jlong};
    use jni::JNIEnv;

    /// Returns the new messages in the high 32 bits and the unread ones in the
    /// low 32, or -1 if it failed; the activity log says why.
    /// `root` is the app's private storage and `nodes` has one address per line.
    #[no_mangle]
    extern "system" fn Java_com_kemloop_app_Background_check(
        mut env: JNIEnv,
        _class: JClass,
        root: JString,
        nodes: JString,
        outside: jboolean,
    ) -> jlong {
        let (Ok(root), Ok(nodes)) = (env.get_string(&root), env.get_string(&nodes)) else {
            return -1;
        };
        let (root, nodes) = (String::from(root), String::from(nodes));
        // A panic must not cross into Java: it would close the app.
        let result = catch_unwind(AssertUnwindSafe(|| {
            crate::journal::open(format!("{root}/activity.log").into());
            let nodes: Vec<String> = nodes.lines().map(str::to_owned).collect();
            super::check(&format!("{root}/account"), &nodes, outside != 0)
        }));
        match result {
            Ok(Ok(found)) => (jlong::from(found.new) << 32) | jlong::from(found.unread),
            _ => -1,
        }
    }
}
