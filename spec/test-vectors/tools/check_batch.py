#!/usr/bin/env python3
"""Independent check of the attestation batch vectors (no Kemloop code involved).

Usage:
    python3 check_batch.py ../kemloop/attestation-batch-v1.json ../kemloop/packet-v1.json

From spec/04 §2 alone it rebuilds every leaf, the root of every batch, and the
root from every leaf's path. Uses only the Python standard library.
"""

import hashlib
import json
import sys


def sha3(b):
    return hashlib.sha3_256(b).digest()


def node(left, right):
    return sha3(b"\x01" + left + right)


def root_of(leaves):
    level = list(leaves)
    while len(level) > 1:
        level = [node(level[i], level[i + 1]) if i + 1 < len(level) else level[i]
                 for i in range(0, len(level), 2)]
    return level[0]


def root_from_path(h, index, count, path):
    path = list(path)
    while count > 1:
        if index ^ 1 < count:
            sibling = path.pop(0)
            h = node(sibling, h) if index & 1 else node(h, sibling)
        index //= 2
        count = (count + 1) // 2
    assert not path, "path too long"
    return h


def main(path, packets_path):
    with open(path) as f:
        v = json.load(f)
    with open(packets_path) as f:
        attestation = bytes.fromhex(json.load(f)["attestation"]["bytes"])
    for b in v["batches"]:
        n = b["count"]
        leaves = [sha3(attestation)] + [
            sha3(b"kemloop batch vector" + i.to_bytes(4, "big")) for i in range(1, n)]
        assert [x.hex() for x in leaves] == b["leaves"], f"leaves of batch {n}"
        root = root_of(leaves)
        assert root.hex() == b["root"], f"root of batch {n}"
        assert len(b["paths"]) == n
        for i, p in enumerate(b["paths"]):
            got = root_from_path(leaves[i], i, n, [bytes.fromhex(h) for h in p])
            assert got == root, f"path {i} of batch {n}"
    print(f"ok: {len(v['batches'])} batches")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
