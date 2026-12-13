package types

import "cosmossdk.io/errors"

// Errors of x/attestations. Codes start at 2: code 1 is reserved by the SDK.
var (
	ErrMalformed      = errors.Register(ModuleName, 2, "malformed attestation")
	ErrBadSignature   = errors.Register(ModuleName, 3, "attestation signature does not verify")
	ErrDuplicate      = errors.Register(ModuleName, 4, "attestation already recorded")
	ErrFutureTime     = errors.Register(ModuleName, 5, "attestation time is too far in the future")
	ErrSignerRevoked  = errors.Register(ModuleName, 6, "signer identity is revoked")
	ErrSignerKey      = errors.Register(ModuleName, 7, "signer key differs from the registered identity")
	ErrInvalidBatch   = errors.Register(ModuleName, 8, "invalid batch")
	ErrNotFound       = errors.Register(ModuleName, 9, "not found")
	ErrUnauthorized   = errors.Register(ModuleName, 10, "unauthorized")
	ErrInvalidParams  = errors.Register(ModuleName, 11, "invalid parameters")
	ErrInvalidRequest = errors.Register(ModuleName, 12, "invalid request")
)
