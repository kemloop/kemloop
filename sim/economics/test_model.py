"""Checks of the economic model.  python3 -m unittest sim/economics/test_model.py"""

import os
import sys
import unittest
from dataclasses import replace

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from mini_node import DEVICES, Device, phone_coverage, plan_usd_gb_month, yearly_income  # noqa: E402
from model import DAYS_PER_YEAR, Params, run, users_at, yearly  # noqa: E402


class ModelTest(unittest.TestCase):
    def setUp(self):
        self.p = Params(name="test", years=2)
        self.h = run(self.p)

    def test_deterministic(self):
        self.assertEqual(self.h, run(self.p))

    def test_issuance_is_conserved(self):
        issued = sum(d["issued_tokens"] for d in self.h)
        self.assertAlmostEqual(self.h[-1]["supply"], self.p.supply_start + issued, places=3)

    def test_users_grow_towards_the_cap(self):
        self.assertAlmostEqual(users_at(self.p, 0), self.p.users_start, places=6)
        self.assertLess(users_at(self.p, 100 * DAYS_PER_YEAR), self.p.users_max + 1)
        self.assertTrue(all(a["users"] <= b["users"] for a, b in zip(self.h, self.h[1:])))

    def test_minimum_nodes_and_nonnegative_costs(self):
        for d in self.h:
            self.assertGreaterEqual(d["nodes"], self.p.min_nodes)
            self.assertGreater(d["node_cost"], 0)
            self.assertGreater(d["validator_cost"], 0)

    def test_more_fees_mean_more_profit(self):
        a = yearly(self.p, self.h)[-1]["node_profit_fees_only_usd"]
        q = replace(self.p, delivery_fee_usd=self.p.delivery_fee_usd * 10)
        b = yearly(q, run(q))[-1]["node_profit_fees_only_usd"]
        self.assertGreater(b, a)

    def test_slower_collection_holds_more_data(self):
        q = replace(self.p, mean_hours_to_collect=24)
        self.assertGreater(run(q)[-1]["held_bytes"], self.h[-1]["held_bytes"])

    def test_no_issuance_means_all_income_from_fees(self):
        q = replace(self.p, issuance_per_year=0.0)
        self.assertEqual(yearly(q, run(q))[-1]["node_income_from_fees_pct"], 100.0)

    def test_lent_space_is_paid_by_the_proven_gigabyte(self):
        whole = Device("one", 10, 0.5)
        half = Device("half", 5, 0.5)
        self.assertAlmostEqual(yearly_income(whole, 0.01), 0.6)
        # Splitting the same space over many accounts earns nothing extra.
        self.assertAlmostEqual(yearly_income(whole, 0.01), 2 * yearly_income(half, 0.01))

    def test_plan_income_does_not_exceed_what_users_pay(self):
        price = plan_usd_gb_month(self.p)
        self.assertAlmostEqual(price * 50 * 2, self.p.vault_usd_month * self.p.vault_node_share)
        self.assertGreater(phone_coverage(self.p), 0)
        self.assertTrue(all(0 < d.proven_share <= 1 for d in DEVICES))


if __name__ == "__main__":
    unittest.main()
