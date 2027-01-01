//! New versions of the app: checks what was downloaded before it is installed
//! (ADR 0013).
//!
//! Each release carries `update.json`, which names the files of the version
//! with their size and SHA-256, and `update.json.mldsa65`, its ML-DSA-65
//! signature, made on the release manager's computer (ADR 0023). The Windows
//! installer has no signature that Windows knows, so this is what proves that
//! it comes from the project.

use std::io::Read;

use pq_crypto::{Signature, VerifyingKey};
use serde::Deserialize;

/// The public half of the update key, as `VerifyingKey::to_bytes` writes it
/// (scripts/release-signing). Only updates signed with it are installed.
const KEY: &[u8] = include_bytes!("../../keys/update.klvk");

/// The file of a newer version for this system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateFile {
    /// The version, such as `0.5.0`.
    pub version: String,
    /// The file's name in the release.
    pub name: String,
    /// Its size in bytes.
    pub size: u32,
    /// Its SHA-256, in lowercase hexadecimal.
    pub sha256: String,
}

#[derive(Deserialize)]
struct Manifest {
    r#type: String,
    version: String,
    files: Vec<ManifestFile>,
}

#[derive(Deserialize)]
struct ManifestFile {
    system: String,
    name: String,
    size: u32,
    sha256: String,
}

/// Reads a release's `update.json`. Returns the file for `system` (`android`
/// or `windows`) if the version is newer than `current`, and nothing if it is
/// not, or if the signature is not the project's.
#[must_use]
pub fn read_update(
    manifest: Vec<u8>,
    signature: Vec<u8>,
    system: String,
    current: String,
) -> Option<UpdateFile> {
    read_with_key(KEY, &manifest, &signature, &system, &current)
}

fn read_with_key(
    key: &[u8],
    manifest: &[u8],
    signature: &[u8],
    system: &str,
    current: &str,
) -> Option<UpdateFile> {
    // No context string: Java, which signs, does not offer it. This key signs
    // nothing else, and `type` says what the file is.
    VerifyingKey::from_bytes(key)
        .ok()?
        .verify(manifest, b"", &Signature::from_bytes(signature).ok()?)
        .ok()?;
    let m: Manifest = serde_json::from_slice(manifest).ok()?;
    if m.r#type != "kemloop-app-update" || parse_version(&m.version)? <= parse_version(current)? {
        return None;
    }
    let file = m.files.into_iter().find(|f| f.system == system)?;
    // The name becomes part of a path on this device.
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    if file.name.starts_with('.') || !file.name.chars().all(plain) {
        return None;
    }
    Some(UpdateFile {
        version: m.version,
        name: file.name,
        size: file.size,
        sha256: file.sha256,
    })
}

fn parse_version(v: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = v
        .split('.')
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// Whether the file at `path` is complete and unchanged.
#[must_use]
pub fn update_file_matches(path: String, sha256: String) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut digest = ring::digest::Context::new(&ring::digest::SHA256);
    let mut buf = vec![0; 1 << 16];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => digest.update(&buf[..n]),
            Err(_) => return false,
        }
    }
    hex::encode(digest.finish()) == sha256
}

#[cfg(test)]
mod tests {
    use super::*;

    // Signed by scripts/release-signing with a key made for its test and then deleted.
    const TEST_KEY: &[u8] = include_bytes!("../../tests/data/update-key.klvk");
    const MANIFEST: &[u8] = include_bytes!("../../tests/data/update.json");
    const SIGNATURE: &[u8] = include_bytes!("../../tests/data/update.json.mldsa65");

    fn read(system: &str, current: &str) -> Option<UpdateFile> {
        read_with_key(TEST_KEY, MANIFEST, SIGNATURE, system, current)
    }

    #[test]
    fn finds_the_file_of_each_system() {
        let f = read("windows", "1.0.9").unwrap();
        assert_eq!((f.version.as_str(), f.size), ("1.1.0", 16));
        assert_eq!(f.name, "kemloop-1.1.0-windows.exe");
        assert_eq!(read("android", "0.4.0").unwrap().name, "kemloop-1.1.0.apk");
        assert_eq!(read("ios", "0.4.0"), None);
    }

    #[test]
    fn never_offers_the_same_or_an_older_version() {
        assert_eq!(read("windows", "1.1.0"), None);
        assert_eq!(read("windows", "1.10.0"), None);
        assert_eq!(read("windows", "2.0.0"), None);
        assert_eq!(read("windows", "unknown"), None);
    }

    #[test]
    fn refuses_what_the_project_did_not_sign() {
        let mut changed = MANIFEST.to_vec();
        let at = changed.windows(5).position(|w| w == b"1.1.0").unwrap();
        changed[at] = b'9';
        assert_eq!(
            read_with_key(TEST_KEY, &changed, SIGNATURE, "windows", "0.4.0"),
            None
        );
        // A good signature, but by another key than the app's.
        assert_eq!(
            read_update(
                MANIFEST.into(),
                SIGNATURE.into(),
                "windows".into(),
                "0.4.0".into()
            ),
            None
        );
    }

    /// Without it the app would never accept another update.
    #[test]
    fn carries_the_update_key() {
        assert!(
            VerifyingKey::from_bytes(KEY).is_ok(),
            "app/rust/keys/update.klvk is not a key: make it with scripts/release-signing/create-keys.cmd"
        );
        assert_ne!(KEY, TEST_KEY);
    }

    #[test]
    fn checks_the_downloaded_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        std::fs::write(&path, b"installer 1.1.0\n").unwrap();
        let sha = read("windows", "0.4.0").unwrap().sha256;
        let matches = |s: &str| update_file_matches(path.to_str().unwrap().into(), s.into());
        assert!(matches(&sha));
        std::fs::write(&path, b"abd").unwrap();
        assert!(!matches(&sha));
        std::fs::remove_file(&path).unwrap();
        assert!(!matches(&sha));
    }
}
