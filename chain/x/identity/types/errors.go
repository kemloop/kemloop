package types

import "cosmossdk.io/errors"

// Errors of x/identity. Codes start at 2: code 1 is reserved by the SDK.
var (
	ErrInvalidVerifyingKey = errors.Register(ModuleName, 2, "invalid ML-DSA-65 verifying key")
	ErrAddressMismatch     = errors.Register(ModuleName, 3, "address does not match the verifying key")
	ErrInvalidReceiveKey   = errors.Register(ModuleName, 4, "invalid receive key")
	ErrTooManyReceiveKeys  = errors.Register(ModuleName, 5, "too many receive keys")
	ErrAlreadyRegistered   = errors.Register(ModuleName, 6, "identity already registered")
	ErrNotFound            = errors.Register(ModuleName, 7, "identity not found")
	ErrRevoked             = errors.Register(ModuleName, 8, "identity revoked")
	ErrUnauthorized        = errors.Register(ModuleName, 9, "unauthorized")
	ErrInvalidParams       = errors.Register(ModuleName, 10, "invalid parameters")
)
