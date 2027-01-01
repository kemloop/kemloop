//! Packets that arrived and are not stored by the app yet (ADR 0022).
//!
//! Collecting a packet deletes it from the nodes, with the key that opens it. If
//! the app stopped before saving the message, it would be gone. So the packet is
//! written here first, and stays until the app says that it saved what it
//! brought. What is kept is the MLS frame, still encrypted for the conversation.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use packet::Digest32;

use crate::account::{io_err, Result};

/// `<dir>/incoming/<created_at>-<packet id>.klcm`, in hex so that the names sort
/// like the inbox.
fn folder(dir: &Path) -> PathBuf {
    dir.join("incoming")
}

/// Keeps what a packet held.
pub(crate) fn keep(dir: &Path, created_at: u64, id: &Digest32, data: &[u8]) -> Result<()> {
    let folder = folder(dir);
    fs::create_dir_all(&folder).map_err(io_err(&folder))?;
    let path = folder.join(format!("{created_at:016x}-{}.klcm", hex::encode(id)));
    let tmp = path.with_extension("tmp");
    File::create(&tmp)
        .and_then(|mut f| {
            f.write_all(data)?;
            f.sync_all()
        })
        .map_err(io_err(&tmp))?;
    fs::rename(&tmp, &path).map_err(io_err(&path))
}

/// A packet kept here.
pub(crate) struct Kept {
    pub path: PathBuf,
    pub id: Digest32,
    pub data: Vec<u8>,
}

/// The packets kept, oldest first.
pub(crate) fn kept(dir: &Path) -> Result<Vec<Kept>> {
    let folder = folder(dir);
    let entries = match fs::read_dir(&folder) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_err(&folder)(e)),
    };
    let mut out = Vec::new();
    for entry in entries {
        let path = entry.map_err(io_err(&folder))?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let id = name
            .strip_suffix(".klcm")
            .and_then(|n| n.split_once('-'))
            .and_then(|(_, id)| hex::decode(id).ok())
            .and_then(|id| Digest32::try_from(id).ok());
        if let Some(id) = id {
            let data = fs::read(&path).map_err(io_err(&path))?;
            out.push(Kept { path, id, data });
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

/// Deletes packets whose messages are saved.
pub(crate) fn forget(paths: &[PathBuf]) -> Result<()> {
    for path in paths {
        match fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(io_err(path)(e)),
            _ => {}
        }
    }
    Ok(())
}
