package types

import errorsmod "cosmossdk.io/errors"

// DefaultMaxReceiveKeys is the default limit of published receive keys.
const DefaultMaxReceiveKeys = 16

// MaxReceiveKeysCeiling bounds the parameter so one identity stays below
// about 600 KB of state.
const MaxReceiveKeysCeiling = 512

// DefaultParams returns the default parameters.
func DefaultParams() Params {
	return Params{MaxReceiveKeys: DefaultMaxReceiveKeys}
}

// Validate checks the parameters.
func (p Params) Validate() error {
	if p.MaxReceiveKeys == 0 || p.MaxReceiveKeys > MaxReceiveKeysCeiling {
		return errorsmod.Wrapf(ErrInvalidParams, "max_receive_keys must be in 1..%d", MaxReceiveKeysCeiling)
	}
	return nil
}
