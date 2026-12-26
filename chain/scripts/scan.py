#!/usr/bin/env python3
"""Writes the public summary that kemloop.com/scan shows, from a chain node.

    chain/scripts/scan.py scan-data.json             write it once
    chain/scripts/scan.py scan-data.json --every 10  keep it up to date

It runs next to the node and asks its RPC (http://localhost:26657), which must
stay closed to the internet: it tells the IP addresses of the other nodes. The
summary only has what is chosen here. Payments carry the wallets and the
amount, which are public. The file never holds IP addresses, names of nodes or
the text of an error, which can contain anything.
"""

import argparse
import base64
import hashlib
import json
import os
import re
import sys
import time
import urllib.parse
import urllib.request
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

COUNTED = 5_000  # newest transactions used to count kinds and failures
LISTED = 200  # newest transactions in the file
BLOCKS = 10
PAGE = 100  # most that the RPC gives at once
MSG_SEND = "/cosmos.bank.v1beta1.MsgSend"
KINDS = {"/cosmos.bank.": "payment", "/kemloop.identity.": "identity", "/kemloop.attestations.": "proof"}


def fields(data):
    """Yields (number, value) of a protobuf message; bytes for nested values."""

    def varint():
        nonlocal at
        value = shift = 0
        while True:
            byte = data[at]
            at += 1
            value |= (byte & 0x7F) << shift
            shift += 7
            if byte < 0x80:
                return value

    at = 0
    while at < len(data):
        tag = varint()
        wire = tag & 7
        if wire == 0:
            yield tag >> 3, varint()
            continue
        size = {1: 8, 5: 4}.get(wire) or varint()
        yield tag >> 3, data[at : at + size]
        at += size


def messages(tx):
    """Yields (type URL, encoded message) of an encoded transaction."""
    for number, body in fields(tx):
        if number == 1:
            for part, message in fields(body):
                if part == 1:
                    parts = dict(fields(message))
                    yield parts[1].decode(), parts.get(2, b"")


def payments(tx):
    for url, message in messages(tx):
        if url != MSG_SEND:
            continue
        parts = list(fields(message))
        ends = {number: value.decode() for number, value in parts if number in (1, 2)}
        for number, coin in parts:
            if number == 3:
                coin = {number: value.decode() for number, value in fields(coin)}
                yield {"from": ends[1], "to": ends[2], "amount": coin[2], "denom": coin[1]}


def kind(tx):
    kinds = {next((name for start, name in KINDS.items() if url.startswith(start)), "other") for url, _ in messages(tx)}
    return kinds.pop() if len(kinds) == 1 else "other"


def reason(log):
    """The fixed description that ends an error of the SDK ("detail: detail:
    description"), or nothing if it does not look like plain words."""
    text = log.rsplit(": ", 1)[-1].strip()
    plain = len(text) <= 80 and re.fullmatch(r"[A-Za-z][A-Za-z0-9 -]*", text)
    return text if plain and not re.search(r"\S{21}|\d{3}", text) else ""


def summary(rpc):
    def ask(method, **params):
        query = urllib.parse.urlencode({k: json.dumps(v) if isinstance(v, str) else v for k, v in params.items()})
        with urllib.request.urlopen(f"{rpc}/{method}?{query}", timeout=30) as response:
            return json.load(response)["result"]

    status = ask("status")
    tip = status["sync_info"]
    height = int(tip["latest_block_height"])
    metas = ask("blockchain", minHeight=max(1, height - BLOCKS + 1), maxHeight=height)["block_metas"]
    blocks = [
        {"height": int(m["header"]["height"]), "time": m["header"]["time"], "transactions": int(m["num_txs"])}
        for m in metas
    ]

    # Up to the height read above, so that a new block does not move the pages.
    found, total = [], 0
    for page in range(1, COUNTED // PAGE + 1):
        answer = ask("tx_search", query=f"tx.height<={height}", per_page=PAGE, page=page, order_by="desc")
        total = int(answer["total_count"])
        found += answer["txs"]
        if len(found) >= total:
            break

    times = {block["height"]: block["time"] for block in blocks}
    kinds, failures, reasons, transactions = Counter(), Counter(), {}, []
    for item in found:
        tx = base64.b64decode(item["tx"])
        result = item["tx_result"]
        code = f"{result['codespace']}/{result['code']}" if result["code"] else ""
        kinds[kind(tx)] += 1
        if code:
            failures[code] += 1
            reasons[code] = reasons.get(code) or reason(result["log"])
        if len(transactions) < LISTED:
            at = int(item["height"])
            if at not in times:
                times[at] = ask("block", height=at)["block"]["header"]["time"]
            transactions.append(
                {
                    "hash": hashlib.sha256(tx).hexdigest().upper(),
                    "height": at,
                    "time": times[at],
                    "kind": kind(tx),
                    "failure": code,
                    "payments": list(payments(tx)),
                }
            )

    return {
        "version": 1,
        "chain": status["node_info"]["network"],
        "updated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "height": height,
        "time": tip["latest_block_time"],
        "validators": int(ask("validators", per_page=1)["total"]),
        "total": total,
        "counted": len(found),
        "kinds": dict(kinds),
        "failures": [{"code": c, "reason": reasons[c], "count": n} for c, n in failures.most_common()],
        "blocks": blocks,
        "transactions": transactions,
    }


def write(rpc, path):
    data = json.dumps(summary(rpc), separators=(",", ":"))
    part = path.with_name(path.name + ".part")
    part.write_text(data, "utf-8")
    os.replace(part, path)  # readers never see half a file


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("file", type=Path)
    parser.add_argument("--rpc", default="http://localhost:26657")
    parser.add_argument("--every", type=float, metavar="SECONDS", help="repeat until stopped")
    args = parser.parse_args()
    if not args.every:
        write(args.rpc, args.file)
        return
    while True:
        try:
            write(args.rpc, args.file)
        except OSError as error:  # the node is restarting: the page shows the age of the last file
            print(f"not written: {error}", file=sys.stderr)
        time.sleep(args.every)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass  # Ctrl+C is how --every is stopped
