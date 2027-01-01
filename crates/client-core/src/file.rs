//! Photos, files and voice messages in a conversation (spec/06 §3.2, `KLFL`).
//!
//! What can hide where a photo was taken is not left to the caller: a photo with
//! anything besides the image cannot be encoded, and is refused when it arrives.

const MAGIC: [u8; 5] = *b"KLFL\x01";
const PHOTO: u8 = 1;
const FILE: u8 = 2;
const VOICE: u8 = 3;

/// The most bytes of a photo, file or voice message.
pub const MAX_FILE: usize = 10 * 1024 * 1024;
/// The longest side of a photo, in pixels.
pub const MAX_PHOTO_SIDE: u16 = 4096;
/// The most bytes of a file name.
pub const MAX_NAME: usize = 200;
/// The most loudness samples of a voice message.
pub const MAX_LEVELS: usize = 64;

/// What the bytes of a [`SharedFile`] are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileContent {
    /// A JPEG image with nothing but the image.
    Photo {
        /// Pixels.
        width: u16,
        /// Pixels.
        height: u16,
    },
    /// Any file, as it is.
    File {
        /// Its name, without folders and safe to show ([`clean_name`]).
        name: String,
    },
    /// A voice message.
    Voice {
        /// How long it lasts.
        duration_ms: u32,
        /// How loud it is along its length, to draw it.
        levels: Vec<u8>,
    },
}

/// A photo, file or voice message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedFile {
    content: FileContent,
    data: Vec<u8>,
}

/// Why something cannot be sent as a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    /// It has no bytes.
    #[error("the file is empty")]
    Empty,
    /// More than [`MAX_FILE`] bytes.
    #[error("the file is larger than {MAX_FILE} bytes")]
    TooLarge,
    /// Not a JPEG image, too many pixels, or something besides the image in it.
    #[error("not a clean JPEG photo")]
    BadPhoto,
    /// Too many loudness samples.
    #[error("too many samples")]
    BadVoice,
}

impl SharedFile {
    /// A photo: a JPEG image without metadata.
    pub fn photo(jpeg: Vec<u8>) -> Result<Self, FileError> {
        let (width, height) = clean_jpeg_size(&jpeg).ok_or(FileError::BadPhoto)?;
        Self::new(FileContent::Photo { width, height }, jpeg)
    }

    /// Any file. What is inside is not changed: it can tell more than its name.
    pub fn file(name: &str, data: Vec<u8>) -> Result<Self, FileError> {
        let name = clean_name(name);
        Self::new(FileContent::File { name }, data)
    }

    /// A voice message, in whatever format the app records.
    pub fn voice(duration_ms: u32, levels: Vec<u8>, data: Vec<u8>) -> Result<Self, FileError> {
        if levels.len() > MAX_LEVELS {
            return Err(FileError::BadVoice);
        }
        let content = FileContent::Voice {
            duration_ms,
            levels,
        };
        Self::new(content, data)
    }

    fn new(content: FileContent, data: Vec<u8>) -> Result<Self, FileError> {
        match data.len() {
            0 => Err(FileError::Empty),
            1..=MAX_FILE => Ok(Self { content, data }),
            _ => Err(FileError::TooLarge),
        }
    }

    /// What it is.
    pub fn content(&self) -> &FileContent {
        &self.content
    }

    /// Its bytes.
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let (kind, meta) = match &self.content {
            FileContent::Photo { .. } => (PHOTO, Vec::new()),
            FileContent::File { name } => (FILE, name.as_bytes().to_vec()),
            FileContent::Voice {
                duration_ms,
                levels,
            } => (VOICE, [&duration_ms.to_be_bytes()[..], levels].concat()),
        };
        let mut out = Vec::with_capacity(MAGIC.len() + 3 + meta.len() + self.data.len());
        out.extend_from_slice(&MAGIC);
        out.push(kind);
        out.extend_from_slice(&(meta.len() as u16).to_be_bytes());
        out.extend_from_slice(&meta);
        out.extend_from_slice(&self.data);
        out
    }

    /// `None` if `body` is malformed or of a kind that this version does not know.
    pub(crate) fn decode(body: &[u8]) -> Option<Self> {
        let rest = body.strip_prefix(&MAGIC)?;
        let (kind, rest) = rest.split_first()?;
        let (len, rest) = rest.split_first_chunk::<2>()?;
        let (meta, data) = rest.split_at_checked(u16::from_be_bytes(*len).into())?;
        let data = || data.to_vec();
        match *kind {
            PHOTO if meta.is_empty() => Self::photo(data()),
            FILE => Self::file(std::str::from_utf8(meta).ok()?, data()),
            VOICE => {
                let (duration, levels) = meta.split_first_chunk::<4>()?;
                Self::voice(u32::from_be_bytes(*duration), levels.to_vec(), data())
            }
            _ => return None,
        }
        .ok()
    }
}

/// A file name that cannot leave its folder nor pass for something else on
/// screen: no path, no control characters, none that change the direction of the
/// text (which make `exe.jpg` out of `gpj.exe`), and none that Windows refuses.
pub fn clean_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let hidden = |c: char| {
        matches!(c,
            '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{feff}')
    };
    let shown: String = last
        .chars()
        .filter(|c| !c.is_control() && !hidden(*c))
        .map(|c| if "<>:\"|?*".contains(c) { '_' } else { c })
        .collect();
    let shown = shown.trim_start().trim_end_matches(['.', ' ']);
    if shown.is_empty() {
        return "file".to_owned();
    }
    if shown.len() <= MAX_NAME {
        return shown.to_owned();
    }
    // Too long: the end, which tells what it is, stays.
    let end = shown.rfind('.').filter(|i| shown.len() - i <= 16);
    let end = &shown[end.unwrap_or(shown.len())..];
    let mut cut = MAX_NAME - end.len();
    while !shown.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}{end}", &shown[..cut])
}

/// The size in pixels of a JPEG image whose header has only what is needed to
/// draw it. `None` if it has anything else, such as the Exif data where cameras
/// write the place, or comments; or if it is not an image that phones open.
fn clean_jpeg_size(data: &[u8]) -> Option<(u16, u16)> {
    let mut rest = data.strip_prefix(&[0xff, 0xd8])?;
    let mut size = None;
    loop {
        let (head, tail) = rest.split_first_chunk::<4>()?;
        let len = usize::from(u16::from_be_bytes([head[2], head[3]])).checked_sub(2)?;
        let (segment, next) = tail.split_at_checked(len)?;
        match head[..2] {
            // JFIF header, without a thumbnail.
            [0xff, 0xe0] if len == 14 && segment.starts_with(b"JFIF\0") => {}
            // Quantisation and Huffman tables, restart interval.
            [0xff, 0xdb | 0xc4 | 0xdd] => {}
            // Start of a baseline, extended or progressive image.
            [0xff, 0xc0..=0xc2] if size.is_none() && len >= 6 => {
                let side = |i: usize| u16::from_be_bytes([segment[i], segment[i + 1]]);
                let (height, width) = (side(1), side(3));
                let ok = 1..=MAX_PHOTO_SIDE;
                if !ok.contains(&width) || !ok.contains(&height) {
                    return None;
                }
                size = Some((width, height));
            }
            // The image itself.
            [0xff, 0xda] => return size.filter(|_| data.ends_with(&[0xff, 0xd9])),
            _ => return None,
        }
        rest = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The structure of a JPEG image of 3 × 2 pixels, with `extra` in its header.
    fn jpeg(extra: &[u8]) -> Vec<u8> {
        let mut v = vec![0xff, 0xd8];
        v.extend(b"\xff\xe0\x00\x10JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
        v.extend(extra);
        v.extend([0xff, 0xc0, 0, 8, 8, 0, 2, 0, 3, 1]);
        v.extend([0xff, 0xda, 0, 3, 1, 0x55, 0xff, 0xd9]);
        v
    }

    #[test]
    fn encoding() {
        let all = [
            SharedFile::photo(jpeg(b"")).unwrap(),
            SharedFile::file("plan.pdf", vec![1, 2]).unwrap(),
            SharedFile::voice(1500, vec![0, 128, 255], vec![9; 4]).unwrap(),
        ];
        for f in all {
            let body = f.encode();
            assert_eq!(SharedFile::decode(&body).as_ref(), Some(&f));
            assert_eq!(SharedFile::decode(&body[..7]), None, "truncated");
        }
        assert_eq!(
            *SharedFile::photo(jpeg(b"")).unwrap().content(),
            FileContent::Photo {
                width: 3,
                height: 2
            }
        );
        assert_eq!(
            SharedFile::decode(b"KLFL\x01\x02\0\x01ab").unwrap().data,
            b"b"
        );
        for bad in [
            &b"KLFL\x02\x02\0\x01ab"[..],
            b"KLFL\x01\x09\0\x01ab",
            b"KLFL\x01\x02\0\x05ab",
            b"KLFL\x01\x02\0\x02ab",
            b"KLFL\x01\x02\0\x01\xffb",
            b"KLFL\x01\x03\0\x03abcd",
        ] {
            assert_eq!(SharedFile::decode(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn limits() {
        let file = |n| SharedFile::file("a", vec![0; n]).map(|_| ());
        assert_eq!(file(0), Err(FileError::Empty));
        assert_eq!(file(MAX_FILE), Ok(()));
        assert_eq!(file(MAX_FILE + 1), Err(FileError::TooLarge));
        let voice = SharedFile::voice(1, vec![0; MAX_LEVELS + 1], vec![1]);
        assert_eq!(voice, Err(FileError::BadVoice));
    }

    #[test]
    fn a_photo_carries_only_the_image() {
        let bad = Err(FileError::BadPhoto);
        // Exif, where cameras write the place; XMP uses the same segment.
        assert_eq!(SharedFile::photo(jpeg(b"\xff\xe1\0\x08Exif\0\0")), bad);
        assert_eq!(SharedFile::photo(jpeg(b"\xff\xfe\0\x04hi")), bad, "comment");
        assert_eq!(SharedFile::photo(b"\x89PNG\r\n\x1a\n".to_vec()), bad);
        let mut more = jpeg(b"");
        more.extend(b"something after the image");
        assert_eq!(SharedFile::photo(more), bad);
        let mut huge = jpeg(b"");
        let size = huge.windows(4).position(|w| w == [0, 2, 0, 3]).unwrap();
        huge[size..size + 4].fill(0xff);
        assert_eq!(SharedFile::photo(huge), bad, "65535 pixels wide");
        let mut body = SharedFile::photo(jpeg(b"")).unwrap().encode();
        body.truncate(8);
        body.extend(jpeg(b"\xff\xe1\0\x08Exif\0\0"));
        assert_eq!(SharedFile::decode(&body), None, "also when it arrives");
    }

    #[test]
    fn names_are_safe() {
        for (name, clean) in [
            ("plan.pdf", "plan.pdf"),
            ("Año nuevo 日本.txt", "Año nuevo 日本.txt"),
            ("../../etc/passwd", "passwd"),
            (r"C:\Users\me\a.txt", "a.txt"),
            ("photo\u{202e}gpj.exe", "photogpj.exe"),
            ("a\nb\0.txt", "ab.txt"),
            ("what?.txt", "what_.txt"),
            ("program.exe. .", "program.exe"),
            ("..", "file"),
            ("", "file"),
        ] {
            assert_eq!(clean_name(name), clean, "{name:?}");
        }
        let long = clean_name(&format!("{}.pdf", "ñ".repeat(300)));
        assert!(long.len() <= MAX_NAME && long.ends_with("ñ.pdf"));
        assert!(clean_name(&"x".repeat(999)).len() == MAX_NAME);
        assert!(clean_name(&format!("a.{}", "x".repeat(999))).len() == MAX_NAME);
    }
}
