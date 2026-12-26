// Package types holds the types and the rule of x/rewards.
package types

import "cosmossdk.io/collections"

const (
	// ModuleName is the name of the module, and of the account with its fund.
	ModuleName = "rewards"
	// StoreKey is the key of the module's store.
	StoreKey = ModuleName
	// KeptResults is how many finished periods the chain remembers.
	KeptResults = 50
)

var (
	// ParamsKey stores the parameters.
	ParamsKey = collections.NewPrefix(0)
	// StateKey stores the state of the rule.
	StateKey = collections.NewPrefix(1)
	// ReportedKey stores the wallets that reported in the current period.
	ReportedKey = collections.NewPrefix(2)
	// ResultsKey stores the finished periods.
	ResultsKey = collections.NewPrefix(3)
	// EarnedKey stores what each wallet received.
	EarnedKey = collections.NewPrefix(4)
)
