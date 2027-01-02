//! Photos, files and voice messages go from one phone to the other, through a
//! local node, using only the functions the app calls.

use std::path::{Path, PathBuf};

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::chats::{
    chat_lines, delete_message, edit_message, list_chats, queue_file, queue_photo, queue_text,
    queue_voice, set_network, sync_chats, ChatFile, FileKind, LineState, SendStep,
};
use kemloop_bridge::api::contacts::{add_contact, block_person, ErrorCode};
use mailbox_node::{Node, NodeConfig};

mod sending;
use sending::deliver;

const MAX_FILE: usize = 10 * 1024 * 1024;

async fn call<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

fn files_in(dir: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(dir.join("files")).unwrap();
    files.map(|f| f.unwrap().path()).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn files_arrive_whole() {
    let node_dir = tempfile::tempdir().unwrap();
    let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let node = Node::start(NodeConfig::new(
        node_dir.path().to_path_buf(),
        listen,
        vec![],
    ))
    .await
    .unwrap();
    let boot: Vec<String> = node.addresses().iter().map(|a| a.to_string()).collect();

    let phones: Vec<_> = (0..2).map(|_| tempfile::tempdir().unwrap()).collect();
    let a = phones[0].path().to_string_lossy().into_owned();
    let b = phones[1].path().to_string_lossy().into_owned();
    let bob = create_account(b.clone()).unwrap();
    let alice = create_account(a.clone()).unwrap();
    let dir = a.clone();
    call(move || set_network(dir, boot, false)).await.unwrap();
    let sync = |dir: &str| {
        let dir = dir.to_owned();
        call(move || sync_chats(dir).unwrap().new_messages)
    };
    let send = |dir: &str| {
        let dir = dir.to_owned();
        call(move || assert_eq!(deliver(&dir), SendStep::Idle))
    };
    let lines = |dir: &str| {
        let chat = list_chats(dir.into()).unwrap()[0].id.clone();
        chat_lines(dir.into(), chat).unwrap()
    };
    let files = |dir: &str| -> Vec<ChatFile> {
        let lines = lines(dir).into_iter();
        lines.filter_map(|l| l.file).collect()
    };
    sync(&a).await;
    sync(&b).await;
    add_contact(b.clone(), "Alice".into(), alice.address.clone()).unwrap();

    // What cannot be sent is refused at once, and nothing stays of it.
    let to = bob.address.clone();
    let refused = |name: &str, data: Vec<u8>| {
        let r = queue_file(a.clone(), to.clone(), None, name.into(), data);
        r.unwrap_err().code
    };
    assert_eq!(refused("empty", vec![]), ErrorCode::EmptyMessage);
    assert_eq!(
        refused("large", vec![0; MAX_FILE + 1]),
        ErrorCode::FileTooLarge
    );
    assert!(list_chats(a.clone()).unwrap().is_empty());

    // Written without a network in between: text and files keep their order.
    let pixels: Vec<u8> = (0..320u32 * 200)
        .flat_map(|i| [(i % 251) as u8, (i % 13) as u8, 90, 255])
        .collect();
    let large: Vec<u8> = (0..3 << 20).map(|i| (i / 7 % 256) as u8).collect();
    queue_text(a.clone(), to.clone(), None, "look".into()).unwrap();
    queue_photo(a.clone(), to.clone(), None, pixels, 320, 200).unwrap();
    let name = "../../invoice.pdf".to_owned();
    queue_file(a.clone(), to.clone(), None, name, large.clone()).unwrap();
    queue_voice(
        a.clone(),
        to.clone(),
        None,
        vec![7; 9000],
        2500,
        vec![1, 200],
    )
    .unwrap();
    let all = lines(&a);
    assert!(all.iter().all(|l| l.state == Some(LineState::Queued)));
    send(&a).await;
    assert_eq!(files_in(phones[0].path()).len(), 3, "the frames are gone");

    assert_eq!(sync(&b).await, 4);
    let got = files(&b);
    let bytes = |f: &ChatFile| std::fs::read(&f.path).unwrap();
    assert_eq!(got.len(), 3);
    assert_eq!(got[0].kind, FileKind::Photo);
    assert_eq!((got[0].width, got[0].height), (320, 200));
    let photo = bytes(&got[0]);
    assert_eq!(photo, bytes(&files(&a)[0]));
    assert!(photo.starts_with(b"\xff\xd8") && !photo.windows(4).any(|w| w == b"Exif"));
    assert_eq!(got[1].kind, FileKind::File);
    assert_eq!(
        (got[1].name.as_str(), got[1].size),
        ("invoice.pdf", 3 << 20)
    );
    assert!(bytes(&got[1]) == large);
    assert_eq!(got[2].kind, FileKind::Voice);
    assert_eq!(
        (got[2].duration_ms, got[2].levels.clone()),
        (2500, vec![1, 200])
    );
    assert!(got
        .iter()
        .all(|f| Path::new(&f.path).parent() == Some(&phones[1].path().join("files"))));

    // They are acknowledged like any message.
    send(&b).await;
    sync(&a).await;
    let states: Vec<_> = lines(&a).iter().filter_map(|l| l.state).collect();
    assert_eq!(states, [LineState::Delivered; 4]);

    // Deleting a photo also deletes its bytes, on both sides. It has no text to edit.
    let chat = list_chats(a.clone()).unwrap()[0].id.clone();
    let photo = lines(&a).into_iter().find(|l| l.file.is_some()).unwrap();
    assert!(edit_message(a.clone(), chat.clone(), photo.seq, "hi".into()).is_err());
    delete_message(a.clone(), chat, photo.seq).unwrap();
    assert_eq!(files_in(phones[0].path()).len(), 2);
    send(&a).await;
    sync(&b).await;
    assert_eq!(files_in(phones[1].path()).len(), 2);
    assert!(lines(&b).iter().any(|l| l.deleted && l.file.is_none()));

    // Nothing of what a blocked person sends is kept.
    block_person(b.clone(), alice.address.clone()).unwrap();
    queue_file(a.clone(), to.clone(), None, "b".into(), vec![1]).unwrap();
    send(&a).await;
    assert_eq!(sync(&b).await, 0);
    assert_eq!(files_in(phones[1].path()).len(), 2);
}
