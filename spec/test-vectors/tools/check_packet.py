#!/usr/bin/env python3
"""Independent check of the packet vectors (no Kemloop code involved).

Usage:
    python3 check_packet.py ../kemloop/packet-v1.json

For every fragment case it recomputes, from the specification alone:
  * the test envelope (BLAKE3 XOF) and packet_id = SHA3-256(envelope),
  * the k original shards (zero padding, 1 KiB blocks),
  * each original fragment's BLAKE3 Merkle digest,
  * fragment_root over all n published digests,
  * the KLFR encoding of every published fragment, including its Merkle path.

It also decodes the KLRC receipt and KLAT attestation field by field and checks
the addresses (SHA-256 of the ML-DSA-65 key, first 20 bytes, Bech32 "kem").
Recovery shards (Reed-Solomon) and ML-DSA-65 signatures are checked by the Rust
tests; the signature scheme is cross-checked against liboqs in pq-crypto-interop.

Requires: pip install blake3
"""

import hashlib
import json
import sys

import blake3

BLOCK = 1024
VK_LEN = 1952
SIG_LEN = 3309


def envelope(length, seed):
    return blake3.blake3(b"kemloop test vector" + bytes([seed])).digest(length=length)


def leaf(block):
    return blake3.blake3(b"\x00" + block).digest()


def node(left, right):
    return blake3.blake3(b"\x01" + left + right).digest()


def levels(leaves):
    out = [list(leaves)]
    while len(out[-1]) > 1:
        prev = out[-1]
        out.append([node(prev[i], prev[i + 1]) if i + 1 < len(prev) else prev[i]
                    for i in range(0, len(prev), 2)])
    return out


def proof(tree, index):
    path = []
    for level in tree[:-1]:
        if index ^ 1 < len(level):
            path.append(level[index ^ 1])
        index //= 2
    return path


def shard_len(length, k):
    per = max(-(-length // k), 1)
    return -(-per // BLOCK) * BLOCK


def digest(data):
    return levels([leaf(data[i:i + BLOCK]) for i in range(0, len(data), BLOCK)])[-1][0]


# Bech32 (BIP 173), enough to encode an address.
CHARSET = "qpzry9x8gf2tvdw0s3jn54khce6mua7l"


def bech32_encode(hrp, data):
    def polymod(values):
        gen = [0x3B6A57B2, 0x26508E6D, 0x1EA119FA, 0x3D4233DD, 0x2A1462B3]
        chk = 1
        for v in values:
            b = chk >> 25
            chk = (chk & 0x1FFFFFF) << 5 ^ v
            for i in range(5):
                chk ^= gen[i] if (b >> i) & 1 else 0
        return chk

    acc, bits, five = 0, 0, []
    for b in data:
        acc = (acc << 8) | b
        bits += 8
        while bits >= 5:
            bits -= 5
            five.append((acc >> bits) & 31)
    if bits:
        five.append((acc << (5 - bits)) & 31)
    expand = [ord(c) >> 5 for c in hrp] + [0] + [ord(c) & 31 for c in hrp]
    pm = polymod(expand + five + [0] * 6) ^ 1
    check = [(pm >> 5 * (5 - i)) & 31 for i in range(6)]
    return hrp + "1" + "".join(CHARSET[d] for d in five + check)


def address(vk):
    return bech32_encode("kem", hashlib.sha256(vk).digest()[:20])


class Reader:
    def __init__(self, b):
        self.b, self.i = b, 0

    def take(self, n):
        assert self.i + n <= len(self.b), "truncated"
        out = self.b[self.i:self.i + n]
        self.i += n
        return out

    def int(self, n):
        return int.from_bytes(self.take(n), "big")


def check_fragments(case):
    length, seed, k, n = case["envelope_len"], case["envelope_seed"], case["k"], case["n"]
    env = envelope(length, seed)
    pid = hashlib.sha3_256(env).digest()
    assert pid.hex() == case["packet_id"], "packet_id"
    size = shard_len(length, k)
    padded = env + b"\x00" * (size * k - length)
    digests = [bytes.fromhex(d) for d in case["fragment_digests"]]
    assert len(digests) == n
    for i in range(k):
        assert digest(padded[i * size:(i + 1) * size]) == digests[i], f"digest {i}"
    tree = levels(digests)
    root = tree[-1][0]
    assert root.hex() == case["fragment_root"], "fragment_root"
    for i, enc in enumerate(case["fragments"]):
        r = Reader(bytes.fromhex(enc))
        assert r.take(4) == b"KLFR" and r.int(1) == 1 and r.int(2) == 0x0301
        assert r.take(32) == pid and r.int(2) == i and r.int(1) == k and r.int(1) == n
        assert r.int(8) == length
        path = [r.take(32) for _ in range(r.int(1))]
        assert path == proof(tree, i), f"proof {i}"
        data = r.take(r.int(4))
        assert len(data) == size and digest(data) == digests[i]
        assert r.i == len(r.b)
    return pid, root


def check_receipt(rec, cases):
    b = bytes.fromhex(rec["bytes"])
    r = Reader(b)
    assert r.take(4) == b"KLRC" and r.int(1) == 1 and r.int(2) == 0x0101
    sender = r.take(20)
    vk = r.take(VK_LEN)
    assert hashlib.sha256(vk).digest()[:20] == sender
    assert address(vk) == rec["sender_address"]
    recipient = r.take(20)
    assert bech32_encode("kem", recipient) == rec["recipient_address"]
    r.take(32)  # receive key fingerprint
    pid, root = r.take(32), r.take(32)
    length, k, n = r.int(8), r.int(1), r.int(1)
    created, expires, payment = r.int(8), r.int(8), r.int(8)
    case = next(c for c in cases if c["envelope_len"] == length and c["k"] == k)
    assert (pid.hex(), root.hex(), n) == (case["packet_id"], case["fragment_root"], case["n"])
    assert expires - created == 72 * 3600 and payment == 0
    r.take(SIG_LEN)
    assert r.i == len(b)
    assert hashlib.sha3_256(b).hexdigest() == rec["digest"]
    return pid, bytes.fromhex(rec["digest"]), rec["recipient_address"]


def check_attestation(att, pid, receipt_digest, recipient):
    b = bytes.fromhex(att["bytes"])
    r = Reader(b)
    assert r.take(4) == b"KLAT" and r.int(1) == 1 and r.int(2) == 0x0101
    assert r.int(1) == 0x01  # collected
    assert r.take(32) == pid and r.take(32) == receipt_digest
    signer, vk = r.take(20), r.take(VK_LEN)
    assert hashlib.sha256(vk).digest()[:20] == signer and address(vk) == recipient
    r.int(8)
    r.take(SIG_LEN)
    assert r.i == len(b)


def main(path):
    with open(path) as f:
        v = json.load(f)
    for case in v["fragments"]:
        check_fragments(case)
    pid, rd, recipient = check_receipt(v["receipt"], v["fragments"])
    check_attestation(v["attestation"], pid, rd, recipient)
    print(f"ok: {len(v['fragments'])} fragment cases, 1 receipt, 1 attestation")


if __name__ == "__main__":
    main(sys.argv[1])
