// Package types holds the types, the KLAT parser and the Merkle rules of
// x/attestations.
package types

import "cosmossdk.io/collections"

const (
	// ModuleName is the name of the module.
	ModuleName = "attestations"
	// StoreKey is the key of the module's store.
	StoreKey = ModuleName
)

var (
	// ParamsKey stores the parameters.
	ParamsKey = collections.NewPrefix(0)
	// RecordsKey stores records by attestation digest.
	RecordsKey = collections.NewPrefix(1)
	// ByReceiptKey indexes records by (receipt digest, attestation digest).
	ByReceiptKey = collections.NewPrefix(2)
	// BatchesKey stores batches by id.
	BatchesKey = collections.NewPrefix(3)
	// BatchSeqKey is the last batch id.
	BatchSeqKey = collections.NewPrefix(4)
)
