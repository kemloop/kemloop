"""The scenarios of simulation v0. Change values here, never in model.py."""

from model import Params

SCENARIOS = [
    # Few users, as in a private beta that grows slowly.
    Params(name="small", users_max=50_000, growth_per_year=1.5, validators=7),
    # The reference case used in the README.
    Params(name="base"),
    # Fast growth to ten million users.
    Params(name="large", users_max=10_000_000, growth_per_year=2.5, validators=50),
    # The base case with no vault plans and no delivery fees: only issuance
    # pays the nodes (what the phase 4 gate must avoid).
    Params(name="issuance-only", delivery_fee_usd=0.0, vault_paid_share=0.0),
    # The base case where users keep files on the nodes for the full 72 h.
    Params(name="slow-collection", mean_hours_to_collect=24.0, uncollected_share=0.2),
]
