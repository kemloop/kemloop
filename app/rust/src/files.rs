//! The photos, files and voice messages of the chats: `<account dir>/files/`.
//!
//! The history ([`crate::history`]) names them; what it does not name is deleted
//! by [`sweep`]. While one waits to be sent, its encrypted frame is next to it.

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use client_core::{FileContent, SharedFile};
use serde::{Deserialize, Serialize};

use crate::api::chats::{ChatFile, FileKind};
use crate::api::contacts::CoreError;
use crate::history::History;

const FRAME: &str = "klcm";

fn folder(dir: &Path) -> PathBuf {
    dir.join("files")
}

/// What the history keeps of a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StoredFile {
    /// Its name in the folder. It is made here, never taken from the other person.
    pub stored: String,
    pub size: u64,
    #[serde(flatten)]
    pub content: StoredContent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum StoredContent {
    Photo { width: u16, height: u16 },
    File { name: String },
    Voice { duration_ms: u32, levels: Vec<u8> },
}

impl StoredFile {
    /// Writes `file` under the name `id`. Writing it twice leaves one.
    pub fn write(dir: &Path, id: &str, file: &SharedFile) -> Result<Self, CoreError> {
        let (content, ending) = match file.content().clone() {
            FileContent::Photo { width, height } => {
                (StoredContent::Photo { width, height }, ".jpg")
            }
            FileContent::File { name } => (StoredContent::File { name }, ""),
            FileContent::Voice {
                duration_ms,
                levels,
            } => (
                StoredContent::Voice {
                    duration_ms,
                    levels,
                },
                // ADTS, as the app records it: Windows picks the player by it.
                ".aac",
            ),
        };
        let stored = format!("{id}{ending}");
        write(&folder(dir).join(&stored), file.data())?;
        Ok(Self {
            stored,
            size: file.data().len() as u64,
            content,
        })
    }

    pub fn read(&self, dir: &Path) -> Result<SharedFile, CoreError> {
        let data = fs::read(self.path(dir)).map_err(CoreError::storage)?;
        match self.content.clone() {
            StoredContent::Photo { .. } => SharedFile::photo(data),
            StoredContent::File { name } => SharedFile::file(&name, data),
            StoredContent::Voice {
                duration_ms,
                levels,
            } => SharedFile::voice(duration_ms, levels, data),
        }
        .map_err(CoreError::storage)
    }

    fn path(&self, dir: &Path) -> PathBuf {
        folder(dir).join(&self.stored)
    }

    fn frame_name(&self) -> String {
        format!("{}.{FRAME}", self.stored)
    }

    /// Keeps the encrypted frame until it is sent: the history would be too
    /// large with it.
    pub fn keep_frame(&self, dir: &Path, frame: &[u8]) -> Result<(), CoreError> {
        write(&folder(dir).join(self.frame_name()), frame)
    }

    pub fn frame(&self, dir: &Path) -> Option<Vec<u8>> {
        fs::read(folder(dir).join(self.frame_name())).ok()
    }

    /// As the app shows it.
    pub fn shown(&self, dir: &Path) -> ChatFile {
        let mut shown = ChatFile {
            kind: FileKind::File,
            name: String::new(),
            size: self.size,
            path: self.path(dir).to_string_lossy().into_owned(),
            width: 0,
            height: 0,
            duration_ms: 0,
            levels: Vec::new(),
        };
        match &self.content {
            StoredContent::Photo { width, height } => {
                shown.kind = FileKind::Photo;
                (shown.width, shown.height) = ((*width).into(), (*height).into());
            }
            StoredContent::File { name } => shown.name.clone_from(name),
            StoredContent::Voice {
                duration_ms,
                levels,
            } => {
                shown.kind = FileKind::Voice;
                shown.duration_ms = *duration_ms;
                shown.levels.clone_from(levels);
            }
        }
        shown
    }
}

fn write(path: &Path, data: &[u8]) -> Result<(), CoreError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(CoreError::storage)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let mut f = fs::File::create(&tmp).map_err(CoreError::storage)?;
    f.write_all(data).map_err(CoreError::storage)?;
    f.sync_all().map_err(CoreError::storage)?;
    fs::rename(&tmp, path).map_err(CoreError::storage)
}

/// Deletes the files that no message of `history` has, and the frames of those
/// that were sent. Call it after saving the history, with its lock still held.
/// What cannot be deleted now is tried again the next time.
pub(crate) fn sweep(dir: &Path, history: &History) {
    let Ok(found) = fs::read_dir(folder(dir)) else {
        return;
    };
    let mut wanted = HashSet::new();
    for e in history.threads.values().flat_map(|t| &t.entries) {
        if let Some(file) = &e.file {
            wanted.insert(file.stored.clone());
            if e.unsent() {
                // Also while it is being written, which needs no lock.
                wanted.insert(format!("{}.tmp", file.frame_name()));
                wanted.insert(file.frame_name());
            }
        }
    }
    for entry in found.flatten() {
        if !wanted.contains(entry.file_name().to_string_lossy().as_ref()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}
