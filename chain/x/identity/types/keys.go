// Package types holds the types, errors and validation rules of x/identity.
package types

import "cosmossdk.io/collections"

const (
	// ModuleName is the name of the module.
	ModuleName = "identity"
	// StoreKey is the key of the module's store.
	StoreKey = ModuleName
)

var (
	// ParamsKey stores the parameters.
	ParamsKey = collections.NewPrefix(0)
	// IdentitiesKey stores identities by address.
	IdentitiesKey = collections.NewPrefix(1)
)
