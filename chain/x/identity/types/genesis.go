package types

import (
	"bytes"
	"fmt"

	"cosmossdk.io/core/address"
)

// DefaultGenesis returns the default genesis state.
func DefaultGenesis() *GenesisState {
	return &GenesisState{Params: DefaultParams()}
}

// Validate checks the genesis state. The address codec turns Bech32
// addresses into bytes.
func (gs GenesisState) Validate(ac address.Codec) error {
	if err := gs.Params.Validate(); err != nil {
		return err
	}
	seen := make(map[string]struct{}, len(gs.Identities))
	for i, id := range gs.Identities {
		if err := id.Validate(ac, gs.Params.MaxReceiveKeys); err != nil {
			return fmt.Errorf("identity %d: %w", i, err)
		}
		if _, dup := seen[id.Address]; dup {
			return fmt.Errorf("identity %d: duplicate address %s", i, id.Address)
		}
		seen[id.Address] = struct{}{}
	}
	return nil
}

// Validate checks one identity.
func (id Identity) Validate(ac address.Codec, maxReceiveKeys uint32) error {
	addr, err := ac.StringToBytes(id.Address)
	if err != nil {
		return err
	}
	if err := ValidateVerifyingKey(id.VerifyingKey); err != nil {
		return err
	}
	if !bytes.Equal(addr, AddressOf(id.VerifyingKey)) {
		return ErrAddressMismatch
	}
	if id.Revoked && len(id.ReceiveKeys) > 0 {
		return fmt.Errorf("revoked identity %s publishes receive keys", id.Address)
	}
	return ValidateReceiveKeys(id.ReceiveKeys, maxReceiveKeys)
}
