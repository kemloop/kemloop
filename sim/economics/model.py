"""Kemloop economic model, version 0 (phase 1).

A deterministic, day-by-day model of the network's traffic, the cost of
running mailbox nodes and validators, and what pays for them: delivery fees,
chain transaction fees, paid vault plans (PRP-0001) and token issuance.

It follows the cadCAD structure (state, policies that read the state, state
updates applied once per step) in plain Python with no dependencies, so it
runs anywhere and gives the same numbers every time. Every input is an
assumption listed in README.md; none of them is a decided parameter.

Usage:  python3 sim/economics/run.py            (all scenarios)
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field, asdict

DAYS_PER_YEAR = 365
GB = 1e9

# Protocol constants taken from the code and the specs.
MLDSA65_SIG = 3309          # bytes per ML-DSA-65 signature (FIPS 204)
RECEIPT_BYTES = 5419        # KLRC (spec/03)
ENVELOPE_OVERHEAD = 1111    # envelope v1 (spec/02)
MAX_RETENTION_H = 72        # spec/05


@dataclass(frozen=True)
class Params:
    """Inputs of one scenario. All values are assumptions (README.md)."""

    name: str
    years: int = 5
    # Users: logistic growth from users_start towards users_max.
    users_start: float = 1_000
    users_max: float = 1_000_000
    growth_per_year: float = 2.0          # logistic rate
    # Traffic per active user per day.
    files_per_user_day: float = 3.0       # photos, voice notes, documents
    mean_file_bytes: float = 1.5e6
    chat_msgs_per_user_day: float = 40.0  # small messages (MLS, phase 2)
    chat_msg_bytes: float = 2_000
    mean_hours_to_collect: float = 4.0    # most phones collect quickly
    uncollected_share: float = 0.03       # held the full 72 h
    rs_expansion: float = 20 / 12         # n / k on five nodes (params_for)
    # Mailbox nodes.
    node_storage_gb: float = 2_000
    node_egress_gb_month: float = 20_000
    node_fixed_usd_month: float = 40.0    # small VPS or home server
    egress_usd_gb: float = 0.01
    min_nodes: int = 5
    # Validators.
    validators: int = 21
    validator_usd_month: float = 300.0    # validator + sentry + backups
    block_seconds: float = 6.0
    # Chain transactions per active user per day (identity updates,
    # attestation batches, payments).
    chain_txs_per_user_day: float = 0.05
    tx_bytes: float = 2 * MLDSA65_SIG + 2_200  # signature, key, body
    # Revenue.
    delivery_fee_usd: float = 0.00002     # per file delivered
    tx_fee_usd: float = 0.002
    vault_paid_share: float = 0.03        # users on a paid vault plan
    vault_usd_month: float = 2.0
    vault_node_share: float = 0.7         # of vault revenue to node operators
    # Token.
    supply_start: float = 1e9
    issuance_per_year: float = 0.05       # share of supply
    token_usd: float = 0.01               # held constant in v0
    issuance_to_nodes: float = 0.5        # rest to validators


@dataclass
class State:
    day: int = 0
    users: float = 0.0
    supply: float = 0.0
    nodes: int = 0
    held_bytes: float = 0.0
    chain_bytes_total: float = 0.0
    # money per day (USD)
    node_cost: float = 0.0
    node_fee_income: float = 0.0
    node_vault_income: float = 0.0
    node_issuance_income: float = 0.0
    validator_cost: float = 0.0
    validator_fee_income: float = 0.0
    validator_issuance_income: float = 0.0
    issued_tokens: float = 0.0
    history: list = field(default_factory=list)


def users_at(p: Params, day: int) -> float:
    """Logistic adoption curve."""
    t = day / DAYS_PER_YEAR
    a = (p.users_max - p.users_start) / p.users_start
    return p.users_max / (1 + a * math.exp(-p.growth_per_year * t))


# ---- policies: read the state, return signals -------------------------------

def policy_traffic(p: Params, s: State) -> dict:
    files = s.users * p.files_per_user_day
    file_bytes = p.mean_file_bytes + ENVELOPE_OVERHEAD
    stored_per_file = file_bytes * p.rs_expansion + RECEIPT_BYTES
    hours = (1 - p.uncollected_share) * p.mean_hours_to_collect + p.uncollected_share * MAX_RETENTION_H
    # Little's law: bytes held = arrival rate × time held.
    held = files * stored_per_file * hours / 24
    chat = s.users * p.chat_msgs_per_user_day * p.chat_msg_bytes
    egress = files * file_bytes * p.rs_expansion * 2 + chat * 2  # in and out
    return {"files": files, "held": held, "egress": egress}


def policy_nodes(p: Params, traffic: dict) -> dict:
    by_storage = traffic["held"] / (p.node_storage_gb * GB * 0.5)  # 50 % headroom
    by_egress = traffic["egress"] * 30 / (p.node_egress_gb_month * GB)
    nodes = max(p.min_nodes, math.ceil(max(by_storage, by_egress)))
    cost = nodes * p.node_fixed_usd_month / 30 + traffic["egress"] / GB * p.egress_usd_gb
    return {"nodes": nodes, "node_cost": cost}


def policy_chain(p: Params, s: State) -> dict:
    blocks = 86_400 / p.block_seconds
    commit_bytes = blocks * p.validators * (MLDSA65_SIG + 100)
    txs = s.users * p.chain_txs_per_user_day
    return {
        "chain_bytes": commit_bytes + txs * p.tx_bytes,
        "tx_fees": txs * p.tx_fee_usd,
        "validator_cost": p.validators * p.validator_usd_month / 30,
    }


def policy_revenue(p: Params, s: State, traffic: dict) -> dict:
    vault = s.users * p.vault_paid_share * p.vault_usd_month / 30
    return {
        "delivery_fees": traffic["files"] * p.delivery_fee_usd,
        "vault_nodes": vault * p.vault_node_share,
    }


def policy_issuance(p: Params, s: State) -> dict:
    tokens = s.supply * p.issuance_per_year / DAYS_PER_YEAR
    return {
        "tokens": tokens,
        "to_nodes_usd": tokens * p.issuance_to_nodes * p.token_usd,
        "to_validators_usd": tokens * (1 - p.issuance_to_nodes) * p.token_usd,
    }


# ---- one step: apply all updates at once ------------------------------------

def step(p: Params, s: State) -> State:
    s.users = users_at(p, s.day)
    traffic = policy_traffic(p, s)
    nodes = policy_nodes(p, traffic)
    chain = policy_chain(p, s)
    rev = policy_revenue(p, s, traffic)
    iss = policy_issuance(p, s)

    s.nodes = nodes["nodes"]
    s.held_bytes = traffic["held"]
    s.chain_bytes_total += chain["chain_bytes"]
    s.node_cost = nodes["node_cost"]
    s.node_fee_income = rev["delivery_fees"]
    s.node_vault_income = rev["vault_nodes"]
    s.node_issuance_income = iss["to_nodes_usd"]
    s.validator_cost = chain["validator_cost"]
    s.validator_fee_income = chain["tx_fees"]
    s.validator_issuance_income = iss["to_validators_usd"]
    s.issued_tokens = iss["tokens"]
    s.supply += iss["tokens"]
    s.history.append(snapshot(s))
    s.day += 1
    return s


def snapshot(s: State) -> dict:
    d = asdict(s)
    d.pop("history")
    return d


def run(p: Params) -> list[dict]:
    s = State(supply=p.supply_start)
    for _ in range(p.years * DAYS_PER_YEAR):
        step(p, s)
    return s.history


def yearly(p: Params, history: list[dict]) -> list[dict]:
    """Sums and end-of-year values per year, per node and per validator."""
    out = []
    for y in range(p.years):
        days = history[y * DAYS_PER_YEAR:(y + 1) * DAYS_PER_YEAR]
        last = days[-1]
        tot = lambda k: sum(d[k] for d in days)  # noqa: E731
        node_cost = tot("node_cost")
        node_fees = tot("node_fee_income") + tot("node_vault_income")
        node_iss = tot("node_issuance_income")
        val_cost = tot("validator_cost")
        val_fees = tot("validator_fee_income")
        val_iss = tot("validator_issuance_income")
        mean_nodes = sum(d["nodes"] for d in days) / len(days)
        out.append({
            "year": y + 1,
            "users_end": round(last["users"]),
            "mailbox_nodes_end": last["nodes"],
            "held_gb_end": round(last["held_bytes"] / GB, 1),
            "chain_gb_total": round(last["chain_bytes_total"] / GB, 1),
            "node_profit_fees_only_usd": round((node_fees - node_cost) / mean_nodes),
            "node_profit_with_issuance_usd": round((node_fees + node_iss - node_cost) / mean_nodes),
            "node_income_from_fees_pct": round(100 * node_fees / max(node_fees + node_iss, 1e-9), 1),
            "validator_profit_fees_only_usd": round((val_fees - val_cost) / p.validators),
            "validator_profit_with_issuance_usd": round((val_fees + val_iss - val_cost) / p.validators),
            "issued_tokens": round(tot("issued_tokens")),
        })
    return out
