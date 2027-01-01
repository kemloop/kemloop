#!/usr/bin/env python3
"""Independent check of the recovery vectors (no Kemloop code involved).

Usage:
    python3 check_recovery.py ../kemloop/recovery-v1.json

From spec/09 alone it opens every passphrase backup (Argon2id and AES-256-GCM
from the `cryptography` package, version 44 or later), checks that a wrong
passphrase fails, does the same with the account backup, and rebuilds the identity seed from every 3-of-5 subset of the
shares with Lagrange interpolation over GF(2^8) written here from the spec. The
recovered seeds are compared with the stated ones and their addresses with the
stated addresses through the ML-DSA-65 public keys of identity-v1.json.
The identity transfer is an ordinary envelope (spec/02, checked by
check_envelope.py); it is opened by crates/recovery's test.
Requires: pip install "cryptography>=44".
"""

import hashlib
import itertools
import json
import os
import sys
import unicodedata

from cryptography.exceptions import InvalidTag
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from cryptography.hazmat.primitives.kdf.argon2 import Argon2id

KLBK = b"KLBK\x01\x05\x01"
KLSH = b"KLSH\x01\x05\x02"
KLBA = b"KLBA\x01\x05\x03"


def open_backup(b, passphrase):
    assert len(b) == 7 + 20 + 12 + 16 + 12 + 32 + 16 and b[:7] == KLBK
    m, t, p = (int.from_bytes(b[27 + 4 * i:31 + 4 * i], "big") for i in range(3))
    salt, nonce = b[39:55], b[55:67]
    key = Argon2id(salt=salt, length=32, iterations=t, lanes=p,
                   memory_cost=m).derive(passphrase)
    return b[7:27], (m, t, p), AESGCM(key).decrypt(nonce, b[67:], b[:67])


def open_account(b, password):
    assert b[:7] == KLBA and (len(b) - 47 - 16) % 4096 == 0
    m, t, p = (int.from_bytes(b[7 + 4 * i:11 + 4 * i], "big") for i in range(3))
    password = unicodedata.normalize("NFC", password.strip()).encode()
    key = Argon2id(salt=b[19:35], length=32, iterations=t, lanes=p,
                   memory_cost=m).derive(password)
    plain = AESGCM(key).decrypt(b[35:47], b[47:], b[:47])
    n = int.from_bytes(plain[:4], "big")
    assert not any(plain[4 + n:]), "padding"
    return (m, t, p), json.loads(plain[4:4 + n])


def gf_mul(a, b):
    r = 0
    for _ in range(8):
        if b & 1:
            r ^= a
        b >>= 1
        a = ((a << 1) ^ 0x11B) if a & 0x80 else (a << 1)
    return r


def gf_inv(a):
    # a^254 = a^-1 in GF(2^8)
    r, e = 1, 254
    while e:
        if e & 1:
            r = gf_mul(r, a)
        a = gf_mul(a, a)
        e >>= 1
    return r


def interpolate_at_zero(points):
    """points: list of (x, y) bytes-wise; returns the secret bytes."""
    n = len(points[0][1])
    out = bytearray(n)
    for i, (xi, yi) in enumerate(points):
        # Lagrange basis at 0: prod_{j != i} x_j / (x_j - x_i); minus is xor.
        num, den = 1, 1
        for j, (xj, _) in enumerate(points):
            if j != i:
                num = gf_mul(num, xj)
                den = gf_mul(den, xj ^ xi)
        li = gf_mul(num, gf_inv(den))
        for k in range(n):
            out[k] ^= gf_mul(li, yi[k])
    return bytes(out)


def parse_share(b):
    assert len(b) == 61 and b[:7] == KLSH
    return b[7:27], b[27], b[28], b[29:]


def main(path):
    with open(path) as f:
        v = json.load(f)
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, "..", "kemloop", "identity-v1.json")) as f:
        vk = {k["seed"]: bytes.fromhex(k["klvk"])[7:] for k in json.load(f)["keys"]}

    def address_of(seed_hex):
        return hashlib.sha256(vk[seed_hex]).digest()[:20]

    for c in v["backups"]:
        b = bytes.fromhex(c["klbk"])
        addr, cost, seed = open_backup(b, c["passphrase"].encode())
        assert cost == (c["m_kib"], c["t"], c["p"])
        assert seed.hex() == c["identity_seed"], "backup seed"
        assert addr.hex() == c["address_hex"] == address_of(c["identity_seed"]).hex()
        try:
            open_backup(b, b"wrong passphrase")
            opened = True
        except InvalidTag:
            opened = False
        assert not opened, "a wrong passphrase opened a backup"
        tampered = bytearray(b)
        tampered[30] ^= 1  # authenticated header (cost)
        try:
            open_backup(bytes(tampered), c["passphrase"].encode())
            accepted = True
        except InvalidTag:
            accepted = False
        assert not accepted, "a changed header was accepted"

    a = v["account"]
    cost, contents = open_account(bytes.fromhex(a["klba"]), a["password"])
    assert cost == (a["m_kib"], a["t"], a["p"]) and contents == a["contents"]
    assert address_of(contents["identity"]).hex() == v["backups"][0]["address_hex"]
    try:
        open_account(bytes.fromhex(a["klba"]), "contrasena larga")
        opened = True
    except InvalidTag:
        opened = False
    assert not opened, "a wrong password opened an account backup"

    s = v["shares"]
    parsed = [parse_share(bytes.fromhex(h)) for h in s["klsh"]]
    assert all(p[0].hex() == s["address_hex"] and p[1] == s["threshold"] for p in parsed)
    assert sorted(p[2] for p in parsed) == list(range(1, len(parsed) + 1))
    subsets = 0
    for pick in itertools.combinations(parsed, s["threshold"]):
        seed = interpolate_at_zero([(p[2], p[3]) for p in pick])
        assert seed.hex() == s["identity_seed"], "shares"
        subsets += 1
    two = interpolate_at_zero([(p[2], p[3]) for p in parsed[:2]])
    assert two.hex() != s["identity_seed"], "two shares must not give the seed"
    assert address_of(s["identity_seed"]).hex() == s["address_hex"]
    print(f"ok: {len(v['backups'])} backups, 1 account backup, {subsets} share subsets")


if __name__ == "__main__":
    main(sys.argv[1])
