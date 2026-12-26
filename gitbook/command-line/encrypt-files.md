---
description: "Encrypt and decrypt files with post-quantum cryptography (ML-KEM-768 and AES-256-GCM) using the kemloop command. No account or network needed."
---

# Encrypt a file with post-quantum cryptography

You can encrypt a file so that only one person can open it, without an account or a network. First [install the command-line tool](install-the-cli.md).

## 1. The recipient creates a key pair

```sh
kemloop keygen alice
```

This writes two files and prints a fingerprint:

| File | What to do with it |
|---|---|
| `alice.pk` | Public key. Give it to anyone who wants to send you files |
| `alice.sk` | Secret key. Keep it private: whoever has it can open your files |

## 2. The sender checks the key

```sh
kemloop fingerprint alice.pk
```

Compare the result with Alice in person or on a call. This shows that nobody replaced the key on the way.

## 3. The sender encrypts

```sh
kemloop encrypt --to alice.pk photo.jpg photo.jpg.klpe
```

Send `photo.jpg.klpe` in any way you like.

## 4. The recipient decrypts

```sh
kemloop decrypt --key alice.sk photo.jpg.klpe photo.jpg
```

If the file was changed on the way, decryption fails instead of giving a damaged file.

## Good to know

* Use `-` instead of a file name to read from standard input or write to standard output.
* The file is encrypted but not signed: it does not prove who sent it. To send with proof of origin, [use an account](send-files.md).
* The whole file is held in memory, so very large files need a lot of it.
* The format is stable and documented in the [envelope specification](https://github.com/kemloop/kemloop/blob/main/spec/02-envelope.md).
