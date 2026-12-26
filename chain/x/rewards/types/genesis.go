package types

import (
	"fmt"

	"cosmossdk.io/core/address"
)

// DefaultGenesis returns the default genesis state. Its fund is empty and nobody
// may say how many nodes are wanted, so it pays nothing.
func DefaultGenesis() *GenesisState {
	return NewGenesis(DefaultParams(), 0)
}

// NewGenesis returns the genesis state at the start of the first period.
func NewGenesis(p Params, wanted uint64) *GenesisState {
	return &GenesisState{Params: p, State: State{Period: 1, Price: p.StartPrice, Wanted: wanted}}
}

// Validate checks the genesis state.
func (gs GenesisState) Validate(ac address.Codec) error {
	if err := gs.Params.Validate(); err != nil {
		return err
	}
	if gs.Params.Operator != "" {
		if _, err := ac.StringToBytes(gs.Params.Operator); err != nil {
			return fmt.Errorf("operator: %w", err)
		}
	}
	p := gs.Params
	switch s := gs.State; {
	case s.Period == 0:
		return fmt.Errorf("periods start at 1")
	case s.Price < p.StartPrice*uint64(p.Floor)/One || s.Price > p.StartPrice*uint64(p.Ceiling)/One:
		return fmt.Errorf("price %d is outside its limits", s.Price)
	case s.Wanted > MaxWanted:
		return ErrInvalidWanted
	case len(s.Uses) > int(p.Window):
		return fmt.Errorf("more uses than the window")
	}
	for _, r := range gs.Reported {
		if _, err := ac.StringToBytes(r); err != nil {
			return fmt.Errorf("reported: %w", err)
		}
	}
	for _, e := range gs.Earned {
		if _, err := ac.StringToBytes(e.Wallet); err != nil {
			return fmt.Errorf("earned: %w", err)
		}
	}
	return nil
}
