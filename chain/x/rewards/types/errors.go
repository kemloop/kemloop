package types

import "cosmossdk.io/errors"

// Errors of x/rewards. Codes start at 2: code 1 is reserved by the SDK.
var (
	ErrInvalidParams = errors.Register(ModuleName, 2, "invalid parameters")
	ErrUnauthorized  = errors.Register(ModuleName, 3, "unauthorized")
	ErrWrongPeriod   = errors.Register(ModuleName, 4, "the report is for another period")
	ErrDuplicate     = errors.Register(ModuleName, 5, "this wallet already reported in this period")
	ErrInvalidWanted = errors.Register(ModuleName, 6, "too many nodes wanted")
)
