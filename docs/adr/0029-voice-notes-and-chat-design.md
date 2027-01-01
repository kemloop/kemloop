# ADR 0029: Voice notes are sound without a container, and the chat gets one writing box

Status: **proposed** (2027-01-01; voice notes and the look of the chat were requested by the project lead, and the technical choices wait for their review)

## Context

The project lead asked for voice notes, and for a chat as tidy as those people already use. Files travel in the chat since [ADR 0026](0026-photos-and-files-in-chats.md), whose format already has a place for a voice note: its duration and up to 64 volume samples.

Recorders usually write MP4 files (`.m4a`), which can carry the time of the recording and, on some phones, the version of Android and the model. That would tell the other person things that the user did not choose to tell.

## Decision

1. **A voice note is AAC-LC, mono, in ADTS frames**: only sound, one frame after another. ADTS has no field for a date, a place or a device.
2. **96 kbit/s**, the least that the encoder of Windows accepts. A minute is about 0.7 MB. Android uses the same value, so that both sides behave alike.
3. **The sound stays in memory while it is recorded.** Nothing is written to disk until the note is sent, and a discarded note leaves nothing behind.
4. **10 minutes at most**, about 7 MB, below the 10 MiB limit of a file. At the limit the note stops and waits to be sent or discarded. The same happens when the app leaves the screen, because Android silences the microphone then. Less than half a second is taken as a slip and not sent.
5. **The duration is counted from the ADTS frames**, not from a clock.
6. **One touch starts to record and another sends**, with the time and the volume in sight. Nothing has to be held down.
7. **Libraries**: [`record`](https://pub.dev/packages/record) (BSD-3-Clause) to record and [`audioplayers`](https://pub.dev/packages/audioplayers) (MIT) to play. Both use what Android and Windows already have, without codecs of their own.
8. **The chat has one writing box** (`app/lib/screens/composer.dart`): the text on top and, below it, buttons of the same size: add on the left, microphone and send on the right. While recording, the same box shows the note.
9. **Messages are grouped** by person and by day, with the time next to a short text. On a computer, Enter sends and Shift+Enter starts a new line.

## Alternatives considered

- **Opus**, a better codec at a third of the size. The recorder does not offer it on Windows, and on Android only from version 10. Including an encoder would add native code to build and review. The player recognizes the sound by itself, so a later version can change the codec.
- **MP4 with its data removed.** It allows more exact jumps inside a note, but it needs code to rewrite the file, and a mistake there would leak what this decision avoids.
- **Holding the button to record**, as other apps do. It works badly with a mouse and for people who cannot keep pressing.

## Consequences

- The app asks for the microphone the first time that a note is recorded, and never before.
- Jumping inside a note can land slightly off, because ADTS has no index.
- The volume samples are encrypted with the message, as the sound is.
- A voice is personal: whoever receives a note can keep it or share it, like any message.
