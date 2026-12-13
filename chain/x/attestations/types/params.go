package types

import errorsmod "cosmossdk.io/errors"

// Default parameters.
const (
	DefaultMaxBatchCount = 1 << 20
	// DefaultMaxFutureSkew matches the 300 s clock skew accepted by mailbox
	// nodes (spec/05-mailbox-protocol.md).
	DefaultMaxFutureSkew = 300
)

// DefaultParams returns the default parameters.
func DefaultParams() Params {
	return Params{MaxBatchCount: DefaultMaxBatchCount, MaxFutureSkew: DefaultMaxFutureSkew}
}

// Validate checks the parameters.
func (p Params) Validate() error {
	if p.MaxBatchCount == 0 {
		return errorsmod.Wrap(ErrInvalidParams, "max_batch_count must be positive")
	}
	if p.MaxFutureSkew > 86400 {
		return errorsmod.Wrap(ErrInvalidParams, "max_future_skew must be at most one day")
	}
	return nil
}
