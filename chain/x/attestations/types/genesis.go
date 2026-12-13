package types

import (
	"fmt"

	"cosmossdk.io/core/address"
)

// DefaultGenesis returns the default genesis state.
func DefaultGenesis() *GenesisState {
	return &GenesisState{Params: DefaultParams()}
}

// Validate checks the genesis state.
func (gs GenesisState) Validate(ac address.Codec) error {
	if err := gs.Params.Validate(); err != nil {
		return err
	}
	seen := map[string]struct{}{}
	for i, r := range gs.Records {
		if len(r.Digest) != 32 || len(r.Subject) != 32 || len(r.Receipt) != 32 {
			return fmt.Errorf("record %d: digests must be 32 bytes", i)
		}
		if _, err := ac.StringToBytes(r.Signer); err != nil {
			return fmt.Errorf("record %d: signer: %w", i, err)
		}
		if _, dup := seen[string(r.Digest)]; dup {
			return fmt.Errorf("record %d: duplicate digest", i)
		}
		seen[string(r.Digest)] = struct{}{}
	}
	for i, b := range gs.Batches {
		if b.Id != uint64(i+1) {
			return fmt.Errorf("batch %d: ids must run 1, 2, 3... in order", i)
		}
		if len(b.Root) != 32 || b.Count == 0 {
			return fmt.Errorf("batch %d: needs a 32-byte root and a positive count", i)
		}
	}
	return nil
}
