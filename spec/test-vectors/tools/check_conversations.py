#!/usr/bin/env python3
"""Independent check of the conversation vectors (no Kemloop or MLS library involved).

Usage:
    python3 check_conversations.py ../kemloop/conversations-v1.json ../kemloop/identity-v1.json

From spec/06 and RFC 9420 alone it decodes every KLCM frame, parses every key
package (TLS presentation language, RFC 9420 §2.1 and §10), checks the suite,
the key sizes of ML-KEM-768 and ML-DSA-65, the lifetime, and the Kemloop
identity binding (credential identity = SHA-256(signature key)[0..20]), and
checks the type, group id and epoch of every transcript frame. ML-DSA-65
signatures are verified by the chain's test with Cloudflare CIRCL
(chain/x/identity/types/keypackage_vectors_test.go). Device credentials are
parsed with check_device.py (spec/01 §6), which imports blake3 through
check_packet.py.
"""

import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from check_device import parse as parse_kldc  # noqa: E402

PREFIX = b"KLCM\x01\x04\x01"
MLS_SUITE = 0x0021  # MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65
MLKEM768_EK = 1184
MLDSA65_VK = 1952
MLDSA65_SIG = 3309
WIRE = {"public_message": 1, "private_message": 2, "welcome": 3, "group_info": 4, "key_package": 5}
CONTENT = {1: "application", 2: "proposal", 3: "commit"}


class Reader:
    def __init__(self, data):
        self.data, self.pos = data, 0

    def take(self, n):
        assert self.pos + n <= len(self.data), "truncated"
        out = self.data[self.pos:self.pos + n]
        self.pos += n
        return out

    def uint(self, n):
        return int.from_bytes(self.take(n), "big")

    def varint(self):
        # RFC 9420 §2.1.2: the top two bits give the length (1, 2 or 4 bytes).
        first = self.data[self.pos]
        n = 1 << (first >> 6)
        assert n in (1, 2, 4), "invalid variable-length integer"
        v = self.uint(n) & ((1 << (8 * n - 2)) - 1)
        assert n == 1 or v >= (1 << (8 * (n // 2) - 2)), "non-minimal length"
        return v

    def vec(self):
        return self.take(self.varint())

    def done(self):
        assert self.pos == len(self.data), "trailing bytes"


def frame(b):
    if len(b) < 8 or b[:7] != PREFIX or b[7] not in (1, 2, 3, 4, 5, 6):
        return None
    return b[7], b[8:]


def extensions(r):
    out = []
    inner = Reader(r.vec())
    while inner.pos < len(inner.data):
        out.append((inner.uint(2), inner.vec()))
    return out


def bound_account(identity, sig_key):
    """spec/06 §2: the account a credential speaks for, or None if it is not
    bound to the signature key. A 20-byte credential is the address of the
    signature key; a longer one is a device certificate (spec/01 §6) whose
    device key is the signature key. The certificate's signature is verified
    by the chain's test with Cloudflare CIRCL."""
    if len(identity) == 20:
        return identity if hashlib.sha256(sig_key).digest()[:20] == identity else None
    cert = parse_kldc(identity)
    if cert is None:
        return None
    account_key, device_key, _ = cert
    return hashlib.sha256(account_key).digest()[:20] if device_key == sig_key else None


def key_package(mls):
    r = Reader(mls)
    assert r.uint(2) == 1, "MLS version"
    assert r.uint(2) == WIRE["key_package"], "wire format"
    assert r.uint(2) == 1, "key package version"
    assert r.uint(2) == MLS_SUITE, "cipher suite"
    assert len(r.vec()) == MLKEM768_EK, "init key"
    # LeafNode
    assert len(r.vec()) == MLKEM768_EK, "encryption key"
    sig_key = r.vec()
    assert len(sig_key) == MLDSA65_VK, "signature key"
    assert r.uint(2) == 1, "credential type must be basic"
    identity = r.vec()
    for _ in range(5):  # capabilities: versions, suites, extensions, proposals, credentials
        r.vec()
    assert r.uint(1) == 1, "leaf node source must be key_package"
    not_before, not_after = r.uint(8), r.uint(8)
    extensions(r)
    assert len(r.vec()) == MLDSA65_SIG, "leaf node signature"
    extensions(r)
    assert len(r.vec()) == MLDSA65_SIG, "key package signature"
    r.done()
    return sig_key, identity, not_before, not_after


def protocol_message(mls):
    r = Reader(mls)
    assert r.uint(2) == 1, "MLS version"
    wire = r.uint(2)
    if wire == WIRE["welcome"]:
        assert r.uint(2) == MLS_SUITE, "welcome cipher suite"
        r.vec()  # secrets
        r.vec()  # encrypted group info
        r.done()
        return "welcome", None
    assert wire == WIRE["private_message"], "messages must be private messages"
    group_id = r.vec()
    epoch = r.uint(8)
    content = CONTENT[r.uint(1)]
    r.vec()  # authenticated data
    r.vec()  # encrypted sender data
    r.vec()  # ciphertext
    r.done()
    return content, (group_id, epoch)


def main(path, identities_path):
    with open(path) as f:
        v = json.load(f)
    with open(identities_path) as f:
        ids = {k["seed"]: k for k in json.load(f)["keys"]}
    at = v["generated_at"]
    assert v["mls_ciphersuite"] == MLS_SUITE

    for c in v["frames"]:
        got = frame(bytes.fromhex(c["bytes"]))
        assert (got is not None) == c["valid"], c["name"]
        if got:
            assert got[0] == c["kind"], c["name"]

    for c in v["key_packages"]:
        kind, mls = frame(bytes.fromhex(c["frame"]))
        assert kind == 1, c["name"]
        sig_key, identity, nb, na = key_package(mls)
        assert sig_key.hex() == c["signature_key"], c["name"]
        assert identity.hex() == c["credential"], c["name"]
        assert nb <= at <= na, f"{c['name']}: lifetime"
        account = bound_account(identity, sig_key)
        assert (account is not None) == c["valid"], f"{c['name']}: identity binding"
        if account is not None:
            assert account.hex() == c["address_hex"], f"{c['name']}: account"
        known = ids.get(c["identity_seed"])
        if known:
            assert bytes.fromhex(known["klvk"])[7:] == sig_key, f"{c['name']}: KLVK"

    t = v["transcript"]
    for s in t["steps"]:
        kind, mls = frame(bytes.fromhex(s["frame"]))
        assert kind == s["kind"], s["step"]
        content, info = protocol_message(mls)
        if kind == 2:
            assert content == "welcome", s["step"]
        else:
            assert content == s["content_type"], s["step"]
            assert info == (bytes.fromhex(t["group_id"]), s["epoch"]), s["step"]
    print(f"ok: {len(v['frames'])} frames, {len(v['key_packages'])} key packages, "
          f"{len(t['steps'])} transcript steps")


if __name__ == "__main__":
    main(*sys.argv[1:3])
