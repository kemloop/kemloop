"""Checks of the reward rule.  python3 -m unittest sim/economics/test_adaptive_rewards.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from adaptive_rewards import (  # noqa: E402
    CASES, NODE_SHARE, DELIVERY_SHARE, Case, Rule, Service, adjust, attack_gain, fake_gb_return, run, summary)


class AdaptiveRewardsTest(unittest.TestCase):
    def test_pays_only_money_that_came_in(self):
        for c in CASES:
            if c.issuance_usd_day:
                continue
            h = run(c)
            to_nodes = sum(d["in"] for d in h) * (NODE_SHARE + DELIVERY_SHARE)
            self.assertAlmostEqual(c.reserve_usd + to_nodes, sum(d["paid"] for d in h) + h[-1]["reserve"], delta=1)
            self.assertTrue(all(d["reserve"] >= 0 for d in h))

    def test_nothing_is_paid_without_customers_or_reserve(self):
        self.assertEqual(sum(d["paid"] for d in run(Case("", vault_share=0.0, reserve_usd=0.0, years=1))), 0)

    def test_price_follows_the_need_within_its_limits(self):
        r = Rule()
        up, down = Service(1.0, 1, 1), Service(1.0, 1, 1)
        for _ in range(1000):
            before = up.price, down.price
            adjust(r, up, 1.0)
            adjust(r, down, 0.1)
            self.assertLessEqual(up.price, before[0] * (1 + r.max_up) + 1e-12)
            self.assertGreaterEqual(down.price, before[1] * (1 - r.max_down) - 1e-12)
        self.assertAlmostEqual(up.price, r.ceiling)
        self.assertAlmostEqual(down.price, r.floor)

    def test_rising_rewards_end_a_shortage_that_a_fixed_reward_does_not(self):
        fixed, adaptive = (summary(c) for c in CASES if c.owners < 0.05)
        self.assertGreater(fixed["short_days"], 5 * adaptive["short_days"])

    def test_cheating_loses_money(self):
        for share in (0.1, 0.5):
            for tight in (False, True):
                self.assertLess(attack_gain(share, tight, fake_demand=0.05), 0)
                self.assertLess(attack_gain(share, tight, withheld=0.2), 0)
        self.assertLess(fake_gb_return(0.7, Rule().subsidy_cap), 1)


if __name__ == "__main__":
    unittest.main()
