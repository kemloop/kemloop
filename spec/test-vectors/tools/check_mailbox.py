#!/usr/bin/env python3
"""Independent check of the mailbox protocol vectors (no Kemloop code involved).

Usage:
    python3 check_mailbox.py ../kemloop/mailbox-v1.json ../kemloop/packet-v1.json \
        ../kemloop/directory-v1.json

From the specification alone (spec/05) it checks:
  * the erasure-code parameters for each network size (§2),
  * the placement key SHA3-256(packet_id || index u16) of every fragment (§2),
  * every retention challenge: its encoding, the block chosen by the nonce, and
    the proof, which must lead from the block to fragment_root (§4); for original
    fragments the block must also equal the bytes of the test envelope,
  * every request and response frame, decoded field by field (§5), against the
    fragments, receipt and attestation of packet-v1.json, and the delivery
    messages (§7) against the key, certificate and query of directory-v1.json.
Requires: pip install blake3
"""

import hashlib
import json
import sys

import blake3

from check_packet import BLOCK, envelope, leaf, node, shard_len


def params_for(nodes):
    if nodes <= 1 or nodes >= 16:
        return 10, 16
    m = -(-16 // nodes)
    f = max(1, (nodes - 1) // 2)
    n = m * nodes
    return n - m * f, n


def root_from_path(h, index, count, path):
    """Root of a Merkle tree where an odd last node is promoted unchanged."""
    path = list(path)
    while count > 1:
        if index ^ 1 < count:
            sibling = path.pop(0)
            h = node(sibling, h) if index & 1 else node(h, sibling)
        index //= 2
        count = (count + 1) // 2
    assert not path, "proof too long"
    return h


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

    def var(self):
        return self.take(self.int(4))

    def end(self):
        assert self.i == len(self.b), "trailing bytes"


def check_params(rows):
    assert [r["nodes"] for r in rows] == list(range(1, 21))
    for r in rows:
        k, n = params_for(r["nodes"])
        assert (r["k"], r["n"]) == (k, n), f"params for {r['nodes']} nodes"
        if 2 <= r["nodes"] <= 15:
            # Losing f nodes, each holding m fragments, must leave k fragments.
            m, f = n // r["nodes"], max(1, (r["nodes"] - 1) // 2)
            assert n - m * f >= k


def check_placement(p):
    pid = bytes.fromhex(p["packet_id"])
    for e in p["keys"]:
        want = hashlib.sha3_256(pid + e["index"].to_bytes(2, "big")).hexdigest()
        assert e["key"] == want, f"placement key {e['index']}"


def check_retention(r):
    length, k, n = r["envelope_len"], r["k"], r["n"]
    env = envelope(length, r["envelope_seed"])
    pid = hashlib.sha3_256(env).digest()
    assert pid.hex() == r["packet_id"], "packet_id"
    size = shard_len(length, k)
    blocks = size // BLOCK
    assert blocks == r["blocks_per_fragment"]
    padded = env + b"\x00" * (size * k - length)
    root = bytes.fromhex(r["fragment_root"])
    for c in r["challenges"]:
        ch = Reader(bytes.fromhex(c["challenge"]))
        assert ch.take(32) == pid
        index = ch.int(2)
        nonce = ch.take(32)
        ch.end()
        assert index == c["fragment_index"] and index < n
        h = blake3.blake3(b"kemloop/retention/v1" + nonce + pid + index.to_bytes(2, "big"))
        block_index = int.from_bytes(h.digest()[:8], "big") % blocks
        assert block_index == c["block_index"], "block index"

        pr = Reader(bytes.fromhex(c["proof"]))
        block = pr.var()
        assert len(block) == BLOCK
        block_path = [pr.take(32) for _ in range(pr.int(1))]
        fragment_path = [pr.take(32) for _ in range(pr.int(1))]
        pr.end()
        digest = root_from_path(leaf(block), block_index, blocks, block_path)
        assert root_from_path(digest, index, n, fragment_path) == root, "proof"
        if index < k:
            start = index * size + block_index * BLOCK
            assert block == padded[start:start + BLOCK], "block is not the envelope's"


def lists(body):
    return [body.var() for _ in range(body.int(2))]


def check_messages(msgs, packets, directory):
    key = directory["prekeys"][1]
    klpr, cert = bytes.fromhex(key["klpr"]), bytes.fromhex(key["certificate"])
    account = bytes.fromhex(key["account_address_hex"])
    kliq = bytes.fromhex(directory["inbox_queries"][0]["kliq"])
    mid = next(c for c in packets["fragments"] if c["envelope_len"] == 1500)
    pid = bytes.fromhex(mid["packet_id"])
    frag0 = bytes.fromhex(mid["fragments"][0])
    receipt = bytes.fromhex(packets["receipt"]["bytes"])
    attestation = bytes.fromhex(packets["attestation"]["bytes"])
    seen = set()
    for m in msgs:
        f = Reader(bytes.fromhex(m["frame"]))
        body = Reader(f.var())
        f.end()
        tag, name = body.int(1), m["name"]
        seen.add((m["kind"], name))
        if m["kind"] == "request":
            if name == "Store":
                assert tag == 0x01 and body.var() == receipt and body.var() == frag0
            elif name == "Fetch":
                assert tag == 0x02 and body.take(32) == pid and body.int(2) == 1
            elif name == "List":
                assert tag == 0x03 and body.take(32) == pid
            elif name == "Challenge":
                assert tag == 0x04 and len(body.var()) == 66
            elif name == "Collected":
                assert tag == 0x05 and body.var() == attestation
            elif name == "PublishPrekeys":
                assert tag == 0x06 and body.var() == cert and lists(body) == [klpr]
            elif name == "TakePrekeys":
                assert tag == 0x07 and body.take(20) == account and body.int(1) == 2
            elif name == "Notify":
                assert tag == 0x08 and body.var() == receipt
            elif name == "Inbox":
                assert tag == 0x09 and body.var() == cert and body.var() == kliq
            elif name == "Meet":
                # A libp2p peer id of an Ed25519 key: identity multihash of its protobuf.
                nodes = lists(body)
                assert tag == 0x0A and len(nodes) == 2
                assert all(len(n) == 38 and n[:6] == bytes.fromhex("002408011220") for n in nodes)
            elif name == "Chain":
                assert tag == 0x0B and body.var() == b'"about"'
            else:
                raise AssertionError(name)
        else:
            if name == "Ok":
                assert tag == 0x80
            elif name == "Fragment":
                assert tag == 0x81 and body.var() == frag0
            elif name == "Indices":
                assert tag == 0x82
                assert [body.int(2) for _ in range(body.int(2))] == [0, 2]
            elif name == "Proof":
                assert tag == 0x83 and len(body.var()) > BLOCK
            elif name == "Prekeys":
                assert tag == 0x84 and body.int(2) == 1
                assert body.var() == cert and body.var() == klpr
            elif name == "Inbox":
                assert tag == 0x85 and lists(body) == [receipt] and body.int(1) == 0
                assert [body.int(2) for _ in range(body.int(1))] == [9, 3]
            elif name == "Chain":
                assert tag == 0x86 and body.var() == b'"not_now"'
            elif name == "Error":
                assert tag == 0xFF and body.int(1) == 4 and body.var() == b"collected"
            else:
                raise AssertionError(name)
        body.end()
    assert len(seen) == 19, "one frame of each of the 19 message types"


def main(path, packets_path, directory_path):
    with open(path) as f:
        v = json.load(f)
    with open(packets_path) as f:
        packets = json.load(f)
    with open(directory_path) as f:
        directory = json.load(f)
    check_params(v["params"])
    check_placement(v["placement"])
    check_retention(v["retention"])
    check_messages(v["messages"], packets, directory)
    print(f"ok: {len(v['params'])} network sizes, {len(v['placement']['keys'])} placement keys, "
          f"{len(v['retention']['challenges'])} retention proofs, {len(v['messages'])} frames")


if __name__ == "__main__":
    main(*sys.argv[1:4])
