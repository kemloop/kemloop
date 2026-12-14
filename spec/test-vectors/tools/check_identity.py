#!/usr/bin/env python3
"""Independent check of the identity vectors (no Kemloop code involved).

Usage:
    python3 check_identity.py ../kemloop/identity-v1.json

For every key it checks, from the specification alone (spec/01 §2 and §4):
  * the KLIK encoding: "KLIK" || 0x01 || 0x0101 || seed(32),
  * the KLVK encoding: "KLVK" || 0x01 || 0x0101 || vk(1952),
  * the fingerprint SHA3-256(vk),
  * the address SHA-256(vk)[0..20] and its Bech32 form with HRP "kem".
For every signature it checks the lengths and that the contexts are distinct.

Deriving the key from the seed and the ML-DSA-65 signatures themselves are checked
against Cloudflare CIRCL and the Cosmos SDK by the chain's Go test
(chain/x/identity/types/identity_vectors_test.go), and against NIST ACVP vectors
by crates/pq-crypto. Requires: pip install blake3 (imported through check_packet.py).
"""

import hashlib
import json
import sys

from check_packet import VK_LEN, SIG_LEN, bech32_encode

PREFIX_KLIK = b"KLIK\x01\x01\x01"
PREFIX_KLVK = b"KLVK\x01\x01\x01"


def check_key(k):
    seed = bytes.fromhex(k["seed"])
    assert len(seed) == 32, "seed length"
    assert bytes.fromhex(k["klik"]) == PREFIX_KLIK + seed, "KLIK"
    klvk = bytes.fromhex(k["klvk"])
    assert klvk[:7] == PREFIX_KLVK and len(klvk) == 7 + VK_LEN, "KLVK"
    vk = klvk[7:]
    assert hashlib.sha3_256(vk).hexdigest() == k["fingerprint"], "fingerprint"
    addr = hashlib.sha256(vk).digest()[:20]
    assert addr.hex() == k["address_hex"], "address"
    assert bech32_encode("kem", addr) == k["address"], "bech32"


def check_signature(s):
    assert len(bytes.fromhex(s["signature"])) == SIG_LEN, "signature length"
    assert len(bytes.fromhex(s["context"])) <= 255, "FIPS 204 context is at most 255 bytes"
    assert s["context"] != s["wrong_context"], "contexts must differ"


def main(path):
    with open(path) as f:
        v = json.load(f)
    for k in v["keys"]:
        check_key(k)
    for s in v["signatures"]:
        check_signature(s)
    seeds = {k["seed"] for k in v["keys"]}
    assert all(s["seed"] in seeds for s in v["signatures"]), "signing key listed"
    print(f"ok: {len(v['keys'])} keys, {len(v['signatures'])} signatures")


if __name__ == "__main__":
    main(sys.argv[1])
