"""Rewards that follow the capacity the network needs (PRP-0004).

One step per day. Two services run on people's computers: the vault (storage,
paid by customers) and message delivery (mailbox and bridges, free for users).
Each has a price per GB that rises when the capacity in use passes a target and
falls when there is too much. What is really paid never exceeds the money that
came in: customers' payments plus a limited daily release from a reserve.

Computers join when the income they can expect passes what their owner wants for
it, and leave when it does not. Every input is an assumption (README.md).
"""

from __future__ import annotations

import math
from dataclasses import dataclass, replace

from mini_node import VAULT_EXPANSION, VAULT_GB_PER_PLAN
from model import DAYS_PER_YEAR, GB, Params, State, policy_traffic, users_at

TB = 1000.0            # GB
MONTH = DAYS_PER_YEAR / 12


@dataclass(frozen=True)
class Rule:
    """The reward rule. `adaptive=False` keeps the starting price for ever."""

    adaptive: bool = True
    target: float = 0.60           # share of the offered capacity in use
    gain: float = 0.10             # reaction per day to a relative gap of 1
    max_up: float = 0.03           # per day
    max_down: float = 0.01
    floor: float = 0.25            # of the starting price
    ceiling: float = 4.0
    window_days: int = 7           # the rule reads a moving average
    # A node is never paid more than this many times what the customer pays per GB.
    subsidy_cap: float = 1.5


@dataclass(frozen=True)
class Case:
    name: str
    rule: Rule = Rule()
    years: int = 5
    vault_share: float = 0.03            # users who pay for a vault plan
    shock_day: int | None = None         # demand is multiplied from this day on
    shock: float = 1.0
    reserve_usd: float = 1_500_000.0     # 15 % of 10^9 tokens at the assumed $0.01
    reserve_release: float = 1 / 1000    # largest part of what is left, per day
    issuance_usd_day: float = 0.0        # new tokens, valued at the assumed $0.01
    owners: float = 0.05                 # users with a computer they could leave on
    # An attacker that holds this share of the vault's capacity from `attack_day` on.
    attacker_share: float = 0.0
    attack_day: int | None = None
    fake_demand: float = 0.0             # extra vault data it buys, as a share of real demand
    withheld: float = 0.0                # part of its own capacity it switches off


@dataclass
class Service:
    start_price: float                   # USD per GB and month paid to nodes
    gb_per_computer: float               # offered by one home computer
    wanted_usd_year: float               # median income an owner wants
    price: float = 0.0
    computers: float = 10.0
    seen: list | None = None

    def __post_init__(self):
        self.price = self.start_price
        self.seen = []


SPREAD = 0.8                    # how much owners differ (log-normal)
JOIN, LEAVE = 0.03, 0.02        # part of the gap closed per day
PROVEN = 0.9                    # as for the home computer in mini_node.py
DEMAND_ELASTICITY = 0.8
CUSTOMER_STEP = 0.05 / MONTH    # customers' price moves at most 5 % per month
NODE_SHARE = 0.7                # of customers' payments
DELIVERY_SHARE = 0.1            # of customers' payments, for message delivery


def willing(income: float, wanted: float) -> float:
    if income <= 0:
        return 0.0
    return 0.5 * (1 + math.erf(math.log(income / wanted) / (SPREAD * math.sqrt(2))))


def adjust(rule: Rule, s: Service, used: float, cap: float = math.inf) -> None:
    s.seen = (s.seen + [used])[-rule.window_days:]
    if not rule.adaptive:
        return
    gap = sum(s.seen) / len(s.seen) / rule.target - 1
    change = min(rule.max_up, max(-rule.max_down, rule.gain * gap))
    s.price = min(rule.ceiling * s.start_price, max(rule.floor * s.start_price, min(cap, s.price) * (1 + change)))


def move(s: Service, owners: float, usd_gb_month: float, used: float) -> None:
    income = usd_gb_month * 12 * s.gb_per_computer * used * PROVEN
    goal = owners * willing(income, s.wanted_usd_year)
    s.computers += (goal - s.computers) * (JOIN if goal > s.computers else LEAVE)
    s.computers = max(1.0, s.computers)


def run(case: Case) -> list[dict]:
    p = Params(name="base")
    list_price = p.vault_usd_month / (VAULT_GB_PER_PLAN * VAULT_EXPANSION)   # per GB held
    vault = Service(list_price * NODE_SHARE, 500, 60)
    # Traffic a home line can give, and a lower wish: the computer is on already.
    delivery = Service(0.01, 300, 15)
    customer_price, reserve, out = list_price, case.reserve_usd, []
    own, vault_owners = 0.0, case.owners
    for day in range(case.years * DAYS_PER_YEAR):
        users = users_at(p, day)
        boost = case.shock if case.shock_day is not None and day >= case.shock_day else 1.0
        attack = case.attack_day is not None and day >= case.attack_day
        real = (users * case.vault_share * VAULT_GB_PER_PLAN * VAULT_EXPANSION * boost
                * (customer_price / list_price) ** -DEMAND_ELASTICITY)
        fake = real * case.fake_demand if attack else 0.0
        if case.attack_day == day:
            # Part of today's computers turn out to be one operator's. It keeps that amount.
            own = case.attacker_share * vault.computers * vault.gb_per_computer
            vault.computers *= 1 - case.attacker_share
            vault_owners *= 1 - case.attacker_share
        own_active = own * (1 - case.withheld)
        active = vault.computers * vault.gb_per_computer + own_active
        wanted = real + fake
        held = min(wanted, active)
        used = min(1.0, wanted / active)

        traffic = policy_traffic(p, State(users=users))["egress"] / GB * MONTH * boost   # GB per month
        line = delivery.computers * delivery.gb_per_computer
        carried, line_used = min(traffic, line), min(1.0, traffic / line)

        # Money of the day.
        paid_by_customers = held * customer_price / MONTH
        income_vault = paid_by_customers * NODE_SHARE
        income_delivery = paid_by_customers * DELIVERY_SHARE
        fund = min(reserve * case.reserve_release, reserve)
        cap = case.rule.subsidy_cap * customer_price
        due_vault = held * PROVEN * min(vault.price, cap) / MONTH
        due_delivery = carried * PROVEN * delivery.price / MONTH
        # Income first; delivery has the first claim on the fund, because it has no customers.
        extra = fund + case.issuance_usd_day
        need_d = max(0.0, due_delivery - income_delivery)
        give_d = min(need_d, extra)
        need_v = max(0.0, due_vault - income_vault)
        give_v = min(need_v, extra - give_d)
        from_reserve = min(fund, max(0.0, give_d + give_v - case.issuance_usd_day))
        # What customers paid and nodes did not need goes to the reserve.
        spare = max(0.0, income_vault - due_vault) + max(0.0, income_delivery - due_delivery)
        reserve += spare - from_reserve
        pay_vault, pay_delivery = min(due_vault, income_vault + give_v), min(due_delivery, income_delivery + give_d)
        rate_v = pay_vault * MONTH / (held * PROVEN) if held else 0.0
        rate_d = pay_delivery * MONTH / (carried * PROVEN) if carried else 0.0

        out.append({
            "day": day, "users": users, "vault_computers": vault.computers,
            "delivery_computers": delivery.computers, "used": used, "line_used": line_used,
            "unserved": 1 - held / wanted if wanted else 0.0, "uncarried": 1 - carried / traffic,
            "price": rate_v, "delivery_price": rate_d, "customer_price": customer_price,
            "in": paid_by_customers, "paid": pay_vault + pay_delivery, "reserve": reserve,
            "extra": give_d + give_v,
            "year_income_vault": rate_v * 12 * vault.gb_per_computer * used * PROVEN,
            "year_income_delivery": rate_d * 12 * delivery.gb_per_computer * line_used * PROVEN,
            "attacker_profit": pay_vault * own_active / active - (fake / wanted * held if wanted else 0) * customer_price / MONTH,
        })
        adjust(case.rule, vault, used, cap)
        adjust(case.rule, delivery, line_used)
        move(vault, users * vault_owners, rate_v, used)
        move(delivery, users * case.owners, rate_d, line_used)
        if case.rule.adaptive:
            wish = min(vault.price, cap) / NODE_SHARE
            customer_price *= 1 + max(-CUSTOMER_STEP, min(CUSTOMER_STEP, wish / customer_price - 1))
    return out


FIXED = Rule(adaptive=False)
SHOCK = dict(shock_day=2 * DAYS_PER_YEAR, shock=3.0)
SCARCE = dict(SHOCK, owners=0.015)
CASES = [
    Case("Fixed reward, demand triples in year 3", rule=FIXED, **SHOCK),
    Case("Adaptive reward, demand triples in year 3", **SHOCK),
    Case("Fixed reward, demand triples, few computers available", rule=FIXED, **SCARCE),
    Case("Adaptive reward, demand triples, few computers available", **SCARCE),
    Case("Adaptive reward, demand falls to a third in year 3", shock_day=2 * DAYS_PER_YEAR, shock=1 / 3),
    Case("Adaptive reward, steady growth"),
    Case("No customers, reserve only", vault_share=0.0),
    Case("No customers, no reserve", vault_share=0.0, reserve_usd=0.0),
    Case("No customers, 5 % new tokens per year", vault_share=0.0, reserve_usd=0.0,
         issuance_usd_day=1e9 * 0.05 * 0.01 / DAYS_PER_YEAR),
]


def attack_gain(share: float, tight: bool = False, **cheat) -> float:
    """Attacker's gain over a year against behaving normally, as a share of its normal income.

    `tight` starts the attack when demand has just tripled and few computers are available.
    """
    start = 2 * DAYS_PER_YEAR
    base = Case("", years=3, attacker_share=share, attack_day=start, **(SCARCE if tight else {}))
    normal = sum(d["attacker_profit"] for d in run(base)[start:])
    return sum(d["attacker_profit"] for d in run(replace(base, **cheat))[start:]) / normal - 1


def summary(case: Case) -> dict:
    h = run(case)
    late = h[2 * DAYS_PER_YEAR:]
    end = h[-1]
    return {
        "short_days": sum(d["unserved"] > 0.01 for d in late),
        "worst": max(d["unserved"] for d in late),
        "slow_days": sum(d["uncarried"] > 0.01 for d in late),
        "peak": max(d["price"] for d in late) * TB,
        "end": end["price"] * TB,
        "customer": end["customer_price"] * TB,
        "computers": end["vault_computers"], "delivery": end["delivery_computers"],
        "income": end["year_income_vault"], "income_delivery": end["year_income_delivery"],
        "extra": sum(d["extra"] for d in h), "paid": sum(d["paid"] for d in h), "reserve": end["reserve"],
    }


def fake_gb_return(share: float, paid_over_customer: float) -> float:
    """What comes back for each dollar spent on storing fake data, at best.

    The network, not the customer, picks who stores it, so an operator with
    `share` of the capacity gets that share of the reward. Above 1, faking pays.
    """
    return share * PROVEN * paid_over_customer


def report() -> str:
    md = ["# Rewards that follow the need for capacity: results", "",
          "Generated by `python3 sim/economics/run.py`. Rule and inputs: `adaptive_rewards.py`; assumptions: `README.md`.",
          "Dollars are at the assumed token price of $0.01, held constant: they are not a forecast.", "",
          "## Growth, shocks and no customers", "",
          "Five years. The columns up to the peak look at years 3 to 5. Rewards are per TB held and month; income is per computer and year at the end, before electricity.", "",
          "| Case | Days with vault data turned away | Worst day | Peak vault reward | Reward at the end | Customer price at the end | Vault computers | Income, vault (500 GB) | Income, delivery (300 GB a month) | Used from the reserve or new tokens |",
          "|---|---|---|---|---|---|---|---|---|---|"]
    for c in CASES:
        r = summary(c)
        md.append(f"| {c.name} | {r['short_days']} | {r['worst']:.0%} | ${r['peak']:,.0f} | ${r['end']:,.0f} | ${r['customer']:,.0f} | "
                  f"{r['computers']:,.0f} | ${r['income']:,.0f} | ${r['income_delivery']:,.0f} | ${r['extra']:,.0f} |"
                  if c.vault_share else
                  f"| {c.name} | – | – | – | – | – | – | – | ${r['income_delivery']:,.0f} | ${r['extra']:,.0f} |")
    md += ["", "## The year after demand triples, with few computers available", "",
           "| Days after | Capacity in use | Data turned away | Reward per TB and month | Customer price | A computer earns, per year |",
           "|---|---|---|---|---|---|"]
    h = run(next(c for c in CASES if c.name.startswith("Adaptive") and c.owners < 0.05))
    for d in (-1, 7, 14, 30, 60, 90, 180, 365):
        x = h[2 * DAYS_PER_YEAR + d]
        md.append(f"| {'before' if d < 0 else d} | {x['used']:.0%} | {x['unserved']:.0%} | ${x['price'] * TB:,.0f} | "
                  f"${x['customer_price'] * TB:,.0f} | ${x['year_income_vault']:,.0f} |")
    md += ["", "## Cheating", "",
           "Change in an operator's yearly income against behaving normally. *Tight*: demand has just tripled and few computers are available.", "",
           "| Share of the capacity | Buys fake data (5 % of demand) | The same, tight | Switches off 20 % of its computers | The same, tight |",
           "|---|---|---|---|---|"]
    for f in (0.1, 0.3, 0.5, 0.8):
        md.append(f"| {f:.0%} | " + " | ".join(
            f"{attack_gain(f, t, **k):+.0%}" for k in (dict(fake_demand=0.05), dict(withheld=0.2)) for t in (False, True)) + " |")
    md += ["", "What comes back, at best, for each dollar spent on fake data. Above $1.00 cheating pays.", "",
           "| Share of the capacity | Nodes get 70 % of what customers pay | Nodes get 1.5 times (the limit of the rule) | Nodes get 5 times |",
           "|---|---|---|---|"]
    for f in (0.1, 0.3, 0.5, 0.8):
        md.append(f"| {f:.0%} | " + " | ".join(f"${fake_gb_return(f, m):.2f}" for m in (0.7, 1.5, 5)) + " |")
    return "\n".join(md) + "\n"
