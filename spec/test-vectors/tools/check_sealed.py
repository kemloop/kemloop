#!/usr/bin/env python3
"""Independent check of the sealed delivery vectors (no Kemloop code involved).

Usage:
    python3 check_sealed.py ../kemloop/sealed-v1.json

From spec/02 §8 and spec/05 §12 alone, with OpenSSL (Python `cryptography`) and
hashlib, it recomputes byte for byte:
  * what the secret of a conversation derives: inboxes, envelope secret, claim,
  * the padding and both envelopes (the ML-KEM shared secret of the first contact
    is an input; `crates/pq-crypto-interop` cross-checks that step),
  * every receipt, notice, query and claim, and the head of every hello,
and refuses the invalid encodings. The ML-DSA-65 signature of a hello is
recomputed by the chain's test with Cloudflare CIRCL
(chain/x/identity/types/sealed_vectors_test.go).
Requires: pip install cryptography (>= 42).
"""

import hashlib
import json
import sys

from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from cryptography.hazmat.primitives.kdf.hkdf import HKDF

SUITE = b"\x01\x06\x01"
KIB = 1024
SIG_LEN = 3309


def u(n, size):
    return n.to_bytes(size, "big")


def sha3(*parts):
    return hashlib.sha3_256(b"".join(parts)).digest()


def hkdf(secret, info, length, salt=None):
    return HKDF(hashes.SHA256(), length, salt, info).derive(secret)


def derive(secret, label, context):
    return hkdf(secret, label + b"\x00" + context, 32)


def padded_len(n):
    for step in (8 * KIB, 32 * KIB, 128 * KIB, 512 * KIB):
        if n <= step:
            return step
    return -(-n // (KIB * KIB)) * KIB * KIB


def pad(data):
    out = u(len(data), 4) + data
    return out + bytes(padded_len(len(out)) - len(out))


def encrypt(okm, header, plaintext, associated_data=b""):
    return header + AESGCM(okm[:32]).encrypt(okm[32:], plaintext, header + associated_data)


def packet_info(i, envelope):
    """spec/05 §12.1. The fragment root is an input: check_packet.py covers it."""
    assert bytes.fromhex(i["packet_id"]) == sha3(envelope), "packet_id"
    assert i["envelope_len"] == len(envelope)
    assert i["expires_at"] - i["created_at"] == 72 * 3600
    b = (sha3(envelope) + bytes.fromhex(i["fragment_root"]) + u(len(envelope), 8)
         + u(i["k"], 1) + u(i["n"], 1) + u(i["created_at"], 8) + u(i["expires_at"], 8))
    assert b.hex() == i["bytes"] and len(b) == 90
    return b


def receipt(claim, info):
    return b"KLSR" + SUITE + sha3(b"kemloop/claim/v1", claim) + info


def notice(kind, inbox, receive_key, klsr):
    return b"KLSN" + SUITE + u(kind, 1) + inbox + receive_key + klsr


def check_conversation(c):
    h = {k: bytes.fromhex(x) for k, x in c.items() if isinstance(x, str)}
    secret, period = h["secret"], c["info"]["created_at"] // 86400
    assert period == c["period"]

    def inbox(p):
        return derive(secret, b"kemloop/sealed/inbox/v1", u(p, 8))

    assert inbox(period) == h["inbox"] and inbox(period - 1) == h["inbox_before"]
    key = derive(secret, b"kemloop/sealed/envelope/v1", u(period, 8))
    assert key == h["envelope_secret"]
    okm = hkdf(key, b"kemloop/pq-crypto/shared-envelope/v1", 44, h["salt"])
    envelope = encrypt(okm, b"KLPE\x01\x00\x03" + h["salt"], pad(h["data"]))
    assert envelope == h["envelope"], "envelope"

    info = packet_info(c["info"], envelope)
    claim = derive(secret, b"kemloop/sealed/claim/v1", info)
    assert claim == h["claim"]
    klsr = receipt(claim, info)
    assert klsr == h["klsr"] and len(klsr) == 129
    klsn = notice(1, h["inbox"], bytes(32), klsr)
    assert klsn == h["klsn"] and len(klsn) == 201
    assert h["klsc"] == b"KLSC" + SUITE + info[:32] + claim

    entries = parse_query(h["klsq"])
    assert entries == [(h["inbox"], 0, bytes(32)),
                       (h["inbox_before"], c["info"]["created_at"] - 5, b"\x11" * 32)]


def check_account(a):
    h = {k: bytes.fromhex(x) for k, x in a.items() if isinstance(x, str)}
    context = b"kemloop/sealed/account/v1"
    content = pad(h["claim"] + u(a["info"]["created_at"], 8) + h["data"])
    info_label = b"kemloop/pq-crypto/envelope/v1\x00" + h["receive_key"]
    okm = hkdf(h["shared_secret"], info_label, 44)
    header = h["envelope"][:7 + 1088]
    assert header[:7] == b"KLPE\x01\x00\x01"
    assert encrypt(okm, header, content, context) == h["envelope"], "envelope"
    klsr = receipt(h["claim"], packet_info(a["info"], h["envelope"]))
    inbox = sha3(context, h["address"])
    assert notice(2, inbox, h["receive_key"], klsr) == h["klsn"]


def check_hello(v):
    b = bytes.fromhex(v["klhi"])
    fingerprint = sha3(bytes.fromhex(v["device_key"]))
    assert len(b) == 40 + SIG_LEN
    assert b[:40] == b"KLHI\x01\x01\x01" + fingerprint + u(int(v["knows_you"]), 1)


def parse_notice(b):
    if len(b) != 201 or b[:7] != b"KLSN" + SUITE or b[72:79] != b"KLSR" + SUITE:
        return None
    k, n = b[183], b[184]
    created, expires = int.from_bytes(b[185:193], "big"), int.from_bytes(b[193:201], "big")
    if b[7] not in (1, 2) or (b[7] == 1 and any(b[40:72])):
        return None
    if not 1 <= k < n or expires <= created or not any(b[175:183]):
        return None
    return b[7], b[8:40]


def parse_query(b):
    count = int.from_bytes(b[7:9], "big")
    if b[:7] != b"KLSQ" + SUITE or not 1 <= count <= 256 or len(b) != 9 + 72 * count:
        return None
    rows = [b[i:i + 72] for i in range(9, len(b), 72)]
    return [(r[:32], int.from_bytes(r[32:40], "big"), r[40:]) for r in rows]


def main(path):
    with open(path) as f:
        v = json.load(f)
    for p in v["padding"]:
        assert padded_len(p["len"]) == p["padded"], p
    check_conversation(v["conversation"])
    check_account(v["account"])
    for h in v["hellos"]:
        check_hello(h)
    parsers = {"KLSN": parse_notice, "KLSQ": parse_query}
    for good in (v["conversation"]["klsn"], v["account"]["klsn"]):
        assert parse_notice(bytes.fromhex(good))
    for i in v["invalid"]:
        assert parsers[i["object"]](bytes.fromhex(i["bytes"])) is None, i["why"]
    print(f"ok: {len(v['padding'])} sizes, a conversation, a first contact, "
          f"{len(v['hellos'])} hellos, {len(v['invalid'])} invalid encodings")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(sys.argv[1])
