package types

import (
	"math/bits"

	errorsmod "cosmossdk.io/errors"
)

// One is 100 % in basis points.
const One = 10_000

// MaxWanted keeps the products of the rule far from overflow.
const MaxWanted = 1_000_000

// DefaultParams returns the rule of PRP-0004 with short periods: the percentages
// are per period, so with 5-minute periods everything happens 288 times faster
// than with the periods of one day of the proposal.
func DefaultParams() Params {
	return Params{
		PeriodSeconds: 300,
		Window:        7,
		TargetUse:     6_000,
		Gain:          1_000,
		MaxUp:         300,
		MaxDown:       100,
		StartPrice:    10_000_000,
		Floor:         2_500,
		Ceiling:       40_000,
		FundRelease:   10,
	}
}

// Validate checks the parameters.
func (p Params) Validate() error {
	switch {
	case p.PeriodSeconds == 0 || p.PeriodSeconds > 86_400*366:
		return errorsmod.Wrap(ErrInvalidParams, "period_seconds must be between 1 and one year")
	case p.Window == 0 || p.Window > 1_000:
		return errorsmod.Wrap(ErrInvalidParams, "window must be between 1 and 1000")
	case p.TargetUse == 0 || p.TargetUse > One:
		return errorsmod.Wrap(ErrInvalidParams, "target_use must be between 1 and 10000")
	case p.Gain > One || p.MaxUp > One || p.MaxDown >= One || p.FundRelease > One:
		return errorsmod.Wrap(ErrInvalidParams, "rates must be at most 10000")
	case p.StartPrice == 0 || p.StartPrice > 1_000_000_000_000:
		return errorsmod.Wrap(ErrInvalidParams, "start_price must be between 1 and 10^12")
	case p.Floor == 0 || p.Floor > One || p.Ceiling < One || p.Ceiling > 100*One:
		return errorsmod.Wrap(ErrInvalidParams, "floor and ceiling must be on each side of 10000")
	}
	return nil
}

// Use is the share of the capacity in use, in basis points: nodes wanted over
// nodes that reported, at most all of it.
func Use(wanted, nodes uint64) uint32 {
	if wanted >= nodes {
		if wanted == 0 {
			return 0
		}
		return One
	}
	return uint32(wanted * One / nodes)
}

// Average is the mean of the uses, or 0 without any.
func Average(uses []uint32) uint32 {
	if len(uses) == 0 {
		return 0
	}
	var sum uint64
	for _, u := range uses {
		sum += uint64(u)
	}
	return uint32(sum / uint64(len(uses)))
}

// NextPrice is the price after a period with this average use (PRP-0004 section 2).
func (p Params) NextPrice(price uint64, use uint32) uint64 {
	change := int64(p.Gain) * (int64(use) - int64(p.TargetUse)) / int64(p.TargetUse)
	change = min(int64(p.MaxUp), max(-int64(p.MaxDown), change))
	next := price * uint64(One+change) / One
	return min(p.StartPrice*uint64(p.Ceiling)/One, max(p.StartPrice*uint64(p.Floor)/One, next))
}

// Payout is what all the nodes receive for a period (PRP-0004 section 3): the
// price for each, but never more than the share of the fund that it releases.
func (p Params) Payout(price, nodes, fund uint64) uint64 {
	hi, lo := bits.Mul64(fund, uint64(p.FundRelease))
	released, _ := bits.Div64(hi, lo, One)
	hi, due := bits.Mul64(price, nodes)
	if hi != 0 {
		return released
	}
	return min(due, released)
}
