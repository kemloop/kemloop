#!/usr/bin/env python3
"""Independent check of the directory vectors (no Kemloop code involved).

Usage:
    python3 check_directory.py ../kemloop/directory-v1.json ../kemloop/device-v1.json

From spec/05 §7 alone it checks the layout of every published one-time key
(KLPR) and inbox query (KLIQ), their ids (SHA3-256), the account addresses
(SHA-256 of the key, first 20 bytes, Bech32 "kem"), that a receive key carries
a KLPK ML-KEM-768 public key, which devices speak for their account (their own
address, or a device certificate from device-v1.json naming the device key for
the account), and that the invalid encodings with a structural fault are
refused. ML-DSA-65 signatures are recomputed byte for byte by the chain's test
with Cloudflare CIRCL (chain/x/identity/types/directory_vectors_test.go).
Requires: pip install blake3 (imported through check_packet.py).
"""

import hashlib
import json
import sys

from check_packet import VK_LEN, SIG_LEN, bech32_encode
from check_device import parse as parse_certificate

KLPR = b"KLPR\x01\x01\x01"
KLIQ = b"KLIQ\x01\x01\x01"
KLPK = b"KLPK\x01\x00\x01"
KLPK_LEN = len(KLPK) + 1184
MAX_PAYLOAD = 32 * 1024


def address(key):
    return hashlib.sha256(key).digest()[:20]


def parse_prekey(b):
    """Returns the fields of a KLPR key, or None if it is malformed."""
    head = len(KLPR) + 1 + 20 + VK_LEN + 16
    if len(b) < head + 4 + SIG_LEN or b[:7] != KLPR:
        return None
    kind = b[7]
    account = b[8:28]
    device = b[28:28 + VK_LEN]
    created = int.from_bytes(b[head - 16:head - 8], "big")
    expires = int.from_bytes(b[head - 8:head], "big")
    n = int.from_bytes(b[head:head + 4], "big")
    payload = b[head + 4:head + 4 + n]
    if len(b) != head + 4 + n + SIG_LEN or kind not in (1, 2, 3, 4):
        return None
    if expires <= created or not 0 < n <= MAX_PAYLOAD:
        return None
    if kind in (1, 3) and (n != KLPK_LEN or payload[:7] != KLPK):
        return None
    return dict(kind=kind, account=account, device=device, created=created,
                expires=expires, payload=payload)


def parse_query(b):
    """Returns the fields of a KLIQ query, or None if it is malformed."""
    if len(b) != 7 + 20 + VK_LEN + 8 + 32 + 8 + SIG_LEN or b[:7] != KLIQ:
        return None
    o = 7 + 20 + VK_LEN
    return dict(account=b[7:27], device=b[27:o],
                after_created=int.from_bytes(b[o:o + 8], "big"),
                after_packet=b[o + 8:o + 40],
                time=int.from_bytes(b[o + 40:o + 48], "big"))


def speaks_for(account, device, certificate):
    if address(device) == account:
        return True
    if not certificate:
        return False
    parsed = parse_certificate(certificate)
    return parsed is not None and address(parsed[0]) == account and parsed[1] == device


def main(path, devices_path):
    with open(path) as f:
        v = json.load(f)
    with open(devices_path) as f:
        certificates = {c["kldc"] for c in json.load(f)["valid"]}
    assert v["prekey_context"] == "kemloop/prekey/v1"
    assert v["inbox_context"] == "kemloop/inbox/v1"
    for k in v["prekeys"]:
        b = bytes.fromhex(k["klpr"])
        p = parse_prekey(b)
        assert p, f"valid key is malformed: {k['name']}"
        assert p["kind"] == k["kind"] and p["payload"].hex() == k["payload"]
        assert p["account"].hex() == k["account_address_hex"]
        assert bech32_encode("kem", p["account"]) == k["account_address"]
        assert p["device"].hex() == k["device_key"]
        assert (p["created"], p["expires"]) == (k["created_at"], k["expires_at"])
        assert hashlib.sha3_256(b).hexdigest() == k["id"]
        if k["certificate"]:
            assert k["certificate"] in certificates, "certificate not from device-v1.json"
        cert = bytes.fromhex(k["certificate"])
        assert speaks_for(p["account"], p["device"], cert) == k["speaks_for_account"], k["name"]
    for q in v["inbox_queries"]:
        p = parse_query(bytes.fromhex(q["kliq"]))
        assert p, f"valid query is malformed: {q['name']}"
        assert p["account"].hex() == q["account_address_hex"]
        assert p["device"].hex() == q["device_key"]
        assert p["after_created"] == q["after_created"]
        assert p["after_packet"].hex() == q["after_packet"]
        assert p["time"] == q["time"]
        assert speaks_for(p["account"], p["device"], bytes.fromhex(q["certificate"]))
    structural = 0
    for c in v["invalid"]:
        b = bytes.fromhex(c["bytes"])
        parse = parse_prekey if c["object"] == "KLPR" else parse_query
        if parse(b) is None:
            structural += 1
    assert structural >= 6, "expected the kind, version, time, payload and length faults"
    print(f"ok: {len(v['prekeys'])} keys, {len(v['inbox_queries'])} queries, "
          f"{structural} structural faults refused, "
          f"{len(v['invalid']) - structural} signature faults left to the chain's check")


if __name__ == "__main__":
    main(*sys.argv[1:3])
