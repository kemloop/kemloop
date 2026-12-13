#!/usr/bin/env python3
"""Independent check of the envelope vectors with OpenSSL (via Python `cryptography`).

Usage:
    python3 check_envelope.py ../kemloop/envelope-v1.json

For each vector it recomputes, without any Kemloop code:
  * SHA3-256 of the encapsulation key,
  * the HKDF-SHA256 key schedule from the ML-KEM shared secret,
  * the envelope header and the AES-256-GCM body,
and decrypts the published envelope. The ML-KEM step itself is cross-checked by
`crates/pq-crypto-interop` against liboqs and RustCrypto `ml-kem`.

Requires: pip install cryptography (>= 42).
"""

import hashlib
import json
import sys

from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from cryptography.hazmat.primitives.kdf.hkdf import HKDF

MAGIC = b"KLPE"
VERSION = 1
SUITE = 0x0001


def main(path):
    with open(path) as f:
        doc = json.load(f)
    label = doc["kdf_label"].encode()
    for v in doc["vectors"]:
        b = {k: bytes.fromhex(x) for k, x in v.items() if k != "name"}
        fingerprint = hashlib.sha3_256(b["ek"]).digest()
        assert fingerprint == b["ek_sha3_256"], v["name"]

        okm = HKDF(
            algorithm=hashes.SHA256(),
            length=44,
            salt=None,
            info=label + b"\x00" + fingerprint,
        ).derive(b["shared_secret"])
        assert okm[:32] == b["aes_key"] and okm[32:] == b["aes_nonce"], v["name"]

        header = MAGIC + bytes([VERSION]) + SUITE.to_bytes(2, "big") + b["kem_ciphertext"]
        body = AESGCM(okm[:32]).encrypt(okm[32:], b["plaintext"], header + b["associated_data"])
        assert header + body == b["envelope"], v["name"]

        env = b["envelope"]
        opened = AESGCM(okm[:32]).decrypt(okm[32:], env[len(header):], env[: len(header)] + b["associated_data"])
        assert opened == b["plaintext"], v["name"]
        print(f"ok  {v['name']}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(sys.argv[1])
