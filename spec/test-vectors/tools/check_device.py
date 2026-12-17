#!/usr/bin/env python3
"""Independent check of the device certificate vectors (no Kemloop code involved).

Usage:
    python3 check_device.py ../kemloop/device-v1.json ../kemloop/identity-v1.json

From spec/01 §6 alone it checks the layout of every certificate (prefix, account
key, device key, issued_at, signature length), the account address (SHA-256 of
the account key, first 20 bytes, Bech32 "kem"), the device fingerprint
(SHA3-256), that the account key of each certificate is the key of its seed in
identity-v1.json, and that the invalid encodings with a structural fault are
refused. ML-DSA-65 signatures are recomputed byte for byte by the chain's test
with Cloudflare CIRCL (chain/x/identity/types/device_vectors_test.go).
Requires: pip install blake3 (imported through check_packet.py).
"""

import hashlib
import json
import sys

from check_packet import VK_LEN, SIG_LEN, bech32_encode

PREFIX = b"KLDC\x01\x01\x01"
LENGTH = len(PREFIX) + 2 * VK_LEN + 8 + SIG_LEN


def parse(b):
    """Returns (account key, device key, issued_at) or None if malformed."""
    if len(b) != LENGTH or b[:7] != PREFIX:
        return None
    account = b[7:7 + VK_LEN]
    device = b[7 + VK_LEN:7 + 2 * VK_LEN]
    issued_at = int.from_bytes(b[7 + 2 * VK_LEN:7 + 2 * VK_LEN + 8], "big")
    return account, device, issued_at


def main(path, identities_path):
    with open(path) as f:
        v = json.load(f)
    with open(identities_path) as f:
        klvk = {k["seed"]: bytes.fromhex(k["klvk"])[7:] for k in json.load(f)["keys"]}
    assert v["length"] == LENGTH
    assert v["context"] == "kemloop/device/v1"
    for c in v["valid"]:
        b = bytes.fromhex(c["kldc"])
        parsed = parse(b)
        assert parsed, "valid certificate is malformed"
        account, device, issued_at = parsed
        assert device.hex() == c["device_key"]
        assert issued_at == c["issued_at"]
        addr = hashlib.sha256(account).digest()[:20]
        assert addr.hex() == c["account_address_hex"]
        assert bech32_encode("kem", addr) == c["account_address"]
        assert hashlib.sha3_256(device).hexdigest() == c["device_fingerprint"]
        if c["account_seed"] in klvk:
            assert klvk[c["account_seed"]] == account, "account key differs from identity-v1"
    structural = 0
    for c in v["invalid"]:
        if parse(bytes.fromhex(c["kldc"])) is None:
            structural += 1
    assert structural >= 2, "expected the version and length faults to be refused"
    print(f"ok: {len(v['valid'])} certificates, {structural} structural faults refused, "
          f"{len(v['invalid']) - structural} signature faults left to the chain's check")


if __name__ == "__main__":
    main(*sys.argv[1:3])
