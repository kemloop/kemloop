// Package app is the Kemloop chain application: module wiring, genesis,
// export and chain-wide constants.
package app

import (
	sdk "github.com/cosmos/cosmos-sdk/types"
)

// Chain-wide constants. They are placeholders until the economics are
// settled (docs/chain-deployment.md, docs/open-decisions.md).
const (
	// AccountAddressPrefix is the Bech32 prefix of accounts, the same "kem"
	// as pq_crypto::Address (ADR 0007).
	AccountAddressPrefix = "kem"
	// ValidatorAddressPrefix is the Bech32 prefix of validator operators.
	ValidatorAddressPrefix = AccountAddressPrefix + "valoper"
	// ConsensusAddressPrefix is the Bech32 prefix of consensus nodes.
	ConsensusAddressPrefix = AccountAddressPrefix + "valcons"
	// BondDenom is the base unit of the staking token (1 TKEM = 10^6 utkem).
	BondDenom = "utkem"
	// DisplayDenom is the display unit of the staking token.
	DisplayDenom = "tkem"
)

func init() {
	// The SDK reads these globals in many places (genesis defaults, CLI
	// flags, address strings), so they are set before anything else runs.
	sdk.DefaultBondDenom = BondDenom
	cfg := sdk.GetConfig()
	cfg.SetBech32PrefixForAccount(AccountAddressPrefix, AccountAddressPrefix+"pub")
	cfg.SetBech32PrefixForValidator(ValidatorAddressPrefix, ValidatorAddressPrefix+"pub")
	cfg.SetBech32PrefixForConsensusNode(ConsensusAddressPrefix, ConsensusAddressPrefix+"pub")
}
