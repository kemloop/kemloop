# ADR 0026: Photos are drawn again before they are sent, and files go as they are

Status: **accepted** (2027-01-01). The project lead asked for photos and files in chats (#103) and approved the change; the design is the maintainers'.

## Context

Chats in the app carried only text. Phones write inside each photo where and when it was taken, and with which phone. Whoever receives the photo can read that, even if the network cannot. The protocol had no content besides text, acknowledgements and changes.

A message already travels as one sealed packet, cut into fragments for the nodes, of up to 64 MiB. So a photo needs no other path, and no server that stores it.

## Decision

1. **A frame of its own**, kind `0x05` ([spec/06 §3.3](../../spec/06-conversations.md)), for photos, files and voice messages. It uses the queue, the marks, the retry button and the deletion of any message. Versions up to 0.9.0 refuse the unknown kind and show nothing.
2. **A photo is drawn again, not cleaned.** The app opens it, turns it as the camera says, makes it smaller (2048 pixels at most on its longest side) and encodes only the pixels as a new JPEG. Nothing of the original file is copied, so there is no list of data to remove that could be incomplete.
3. **The core checks it too, on both sides.** A JPEG with anything besides the image (Exif, XMP, comments, a thumbnail, bytes after the end) cannot be sent as a photo, and is discarded if it arrives.
4. **What a file is depends on its bytes, not on its name or on the button used.** A photo chosen with "File" also loses its data. One that the device cannot open is refused: it is never sent as it is.
5. **Other files go unchanged**, with their name. The app warns about videos, which can carry the place. The name loses folders, hidden characters and those that change the direction of the text, which can pass a program off as a photo.
6. **10 MB at most** for each file. A photo made smaller takes well under that.
7. **The user sees what will be sent before sending it**: the photo as it goes, or the name and size of the file.
8. **Nothing opens by itself.** A file is only saved where the user says. A photo from someone who is not a contact is not even decoded until the user touches it.
9. The picker is the one of the system, so the app asks for no permission to read photos. The copy that Android leaves for the app is deleted once read.

The encoder is `jpeg-encoder` (Rust, without unsafe code unless its SIMD feature is on, which it is not). Its license, MIT or Apache-2.0 plus that of the Independent JPEG Group, is permissive; `deny.toml` allows the latter for this crate only, and the app credits the group on its license page. Opening photos is done by the image code that Flutter already includes.

## Alternatives considered

- **Removing the metadata from the original file.** It keeps the quality, but it needs a parser for each format and misses what it does not know, such as the notes of each maker.
- **Sending the original on request.** It can be added later. Today "File" does not do it for photos, because it would be an easy way to give away the place without knowing it.
- **Files outside the chat, with their key in a message**, as other messengers do. It would allow larger files, downloads on request and sending once to a group. It needs rules of its own for storage and expiry; 10 MB does not justify it yet.
- **Cleaning documents and videos.** Each format hides data in its own way. Promising it and failing would be worse than saying that they go as they are.

## Consequences

- Nodes do not see what a packet contains, but they see its approximate size, and a photo is larger than a text.
- A file takes time on a slow connection, and the app shows the clock, not a percentage. Other messages wait behind it; those that arrive do not.
- Received files are downloaded at once, whether or not the user opens them: up to 10 MB each. Blocking a person discards theirs.
- Photos and files are stored in the account folder without extra encryption, like the history (#107), and are not in the account backup. Deleting a message deletes its file.
- A moving picture (GIF) becomes still. HEIC photos depend on the device: Windows does not open them, and the app says so.
- A program saved on Windows does not get the mark that makes Windows warn about downloads.
- Not included yet: taking a photo from the app, choosing several at once, a text with the photo, and groups (#104).

## How it is checked

- `app/rust/tests/files.rs`: two devices and a node. A photo and a file go from one to the other, arrive with the same bytes, and are deleted on both sides; those of a blocked person leave nothing on disk.
- `app/test/files_test.dart`: a photo with a place inside (made for the test) leaves as pixels, turned correctly; the same one chosen as a file; one that cannot be opened; sizes; photos from strangers.
- `crates/client-core/src/file.rs`: photos with Exif data, comments or bytes after the end are refused when sending and when receiving; limits; names.
- `conversations-v1.json`: a valid header of kind `0x05`.
- Not checked: real phones, and a slow connection.
