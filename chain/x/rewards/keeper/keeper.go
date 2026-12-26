// Package keeper holds the state and the services of x/rewards.
package keeper

import (
	"context"
	"errors"
	stdmath "math"

	"cosmossdk.io/collections"
	"cosmossdk.io/core/address"
	storetypes "cosmossdk.io/core/store"
	"cosmossdk.io/math"

	"github.com/cosmos/cosmos-sdk/codec"
	sdk "github.com/cosmos/cosmos-sdk/types"
	authtypes "github.com/cosmos/cosmos-sdk/x/auth/types"

	"github.com/kemloop/kemloop/chain/x/rewards/types"
)

// BankKeeper is the part of x/bank that this module uses.
type BankKeeper interface {
	GetBalance(ctx context.Context, addr sdk.AccAddress, denom string) sdk.Coin
	SendCoinsFromModuleToAccount(ctx context.Context, module string, to sdk.AccAddress, amt sdk.Coins) error
}

// Keeper stores the state of the rule and pays the nodes.
type Keeper struct {
	addressCodec address.Codec
	bank         BankKeeper
	denom        string

	Schema   collections.Schema
	Params   collections.Item[types.Params]
	State    collections.Item[types.State]
	Reported collections.KeySet[[]byte]
	Results  collections.Map[uint64, types.PeriodResult]
	Earned   collections.Map[[]byte, uint64]
}

// NewKeeper creates the keeper. Rewards are paid in denom.
func NewKeeper(cdc codec.BinaryCodec, storeService storetypes.KVStoreService, ac address.Codec, bank BankKeeper, denom string) Keeper {
	sb := collections.NewSchemaBuilder(storeService)
	k := Keeper{
		addressCodec: ac,
		bank:         bank,
		denom:        denom,
		Params:       collections.NewItem(sb, types.ParamsKey, "params", codec.CollValue[types.Params](cdc)),
		State:        collections.NewItem(sb, types.StateKey, "state", codec.CollValue[types.State](cdc)),
		Reported:     collections.NewKeySet(sb, types.ReportedKey, "reported", collections.BytesKey),
		Results:      collections.NewMap(sb, types.ResultsKey, "results", collections.Uint64Key, codec.CollValue[types.PeriodResult](cdc)),
		Earned:       collections.NewMap(sb, types.EarnedKey, "earned", collections.BytesKey, collections.Uint64Value),
	}
	schema, err := sb.Build()
	if err != nil {
		panic(err)
	}
	k.Schema = schema
	return k
}

// AddressCodec returns the address codec.
func (k Keeper) AddressCodec() address.Codec { return k.addressCodec }

// Fund returns what is left to pay rewards.
func (k Keeper) Fund(ctx context.Context) uint64 {
	amount := k.bank.GetBalance(ctx, authtypes.NewModuleAddress(types.ModuleName), k.denom).Amount
	if !amount.IsUint64() {
		return stdmath.MaxUint64
	}
	return amount.Uint64()
}

// earned returns what a wallet received since the start.
func (k Keeper) earned(ctx context.Context, wallet []byte) (uint64, error) {
	v, err := k.Earned.Get(ctx, wallet)
	if errors.Is(err, collections.ErrNotFound) {
		return 0, nil
	}
	return v, err
}

// reporters returns the wallets that reported in the current period.
func (k Keeper) reporters(ctx context.Context) ([][]byte, error) {
	it, err := k.Reported.Iterate(ctx, nil)
	if err != nil {
		return nil, err
	}
	return it.Keys()
}

// EndBlock closes the period when its time is over: it moves the price and pays
// the nodes that reported. A chain that was stopped does not make up for the
// periods it missed.
func (k Keeper) EndBlock(ctx context.Context) error {
	sdkCtx := sdk.UnwrapSDKContext(ctx)
	now := sdkCtx.BlockTime().Unix()
	p, err := k.Params.Get(ctx)
	if err != nil {
		return err
	}
	s, err := k.State.Get(ctx)
	if err != nil {
		return err
	}
	if s.Started == 0 {
		s.Started = now
		return k.State.Set(ctx, s)
	}
	if now < s.Started+int64(p.PeriodSeconds) {
		return nil
	}

	wallets, err := k.reporters(ctx)
	if err != nil {
		return err
	}
	nodes := uint64(len(wallets))
	s.Uses = append(s.Uses, types.Use(s.Wanted, nodes))
	if extra := len(s.Uses) - int(p.Window); extra > 0 {
		s.Uses = s.Uses[extra:]
	}
	use := types.Average(s.Uses)
	s.Price = p.NextPrice(s.Price, use)

	var paid uint64
	if nodes > 0 {
		each := p.Payout(s.Price, nodes, k.Fund(ctx)) / nodes
		for _, w := range wallets {
			if each > 0 {
				coins := sdk.NewCoins(sdk.NewCoin(k.denom, math.NewIntFromUint64(each)))
				if err := k.bank.SendCoinsFromModuleToAccount(ctx, types.ModuleName, w, coins); err != nil {
					return err
				}
				before, err := k.earned(ctx, w)
				if err != nil {
					return err
				}
				if err := k.Earned.Set(ctx, w, before+each); err != nil {
					return err
				}
				paid += each
			}
			if err := k.Reported.Remove(ctx, w); err != nil {
				return err
			}
		}
	}

	result := types.PeriodResult{
		Period: s.Period, Ended: now, Nodes: nodes, Wanted: s.Wanted, Use: use, Price: s.Price, Paid: paid,
	}
	if err := k.Results.Set(ctx, s.Period, result); err != nil {
		return err
	}
	if s.Period > types.KeptResults {
		if err := k.Results.Remove(ctx, s.Period-types.KeptResults); err != nil {
			return err
		}
	}
	s.Period++
	s.Started = now
	return k.State.Set(ctx, s)
}

// InitGenesis loads the state.
func (k Keeper) InitGenesis(ctx context.Context, gs types.GenesisState) error {
	if err := k.Params.Set(ctx, gs.Params); err != nil {
		return err
	}
	if err := k.State.Set(ctx, gs.State); err != nil {
		return err
	}
	for _, r := range gs.Results {
		if err := k.Results.Set(ctx, r.Period, r); err != nil {
			return err
		}
	}
	for _, e := range gs.Earned {
		w, err := k.addressCodec.StringToBytes(e.Wallet)
		if err != nil {
			return err
		}
		if err := k.Earned.Set(ctx, w, e.Amount); err != nil {
			return err
		}
	}
	for _, r := range gs.Reported {
		w, err := k.addressCodec.StringToBytes(r)
		if err != nil {
			return err
		}
		if err := k.Reported.Set(ctx, w); err != nil {
			return err
		}
	}
	return nil
}

// ExportGenesis writes the state out.
func (k Keeper) ExportGenesis(ctx context.Context) (*types.GenesisState, error) {
	gs := &types.GenesisState{}
	var err error
	if gs.Params, err = k.Params.Get(ctx); err != nil {
		return nil, err
	}
	if gs.State, err = k.State.Get(ctx); err != nil {
		return nil, err
	}
	if err = k.Results.Walk(ctx, nil, func(_ uint64, r types.PeriodResult) (bool, error) {
		gs.Results = append(gs.Results, r)
		return false, nil
	}); err != nil {
		return nil, err
	}
	if err = k.Earned.Walk(ctx, nil, func(w []byte, v uint64) (bool, error) {
		a, err := k.addressCodec.BytesToString(w)
		gs.Earned = append(gs.Earned, types.Earned{Wallet: a, Amount: v})
		return false, err
	}); err != nil {
		return nil, err
	}
	err = k.Reported.Walk(ctx, nil, func(w []byte) (bool, error) {
		a, err := k.addressCodec.BytesToString(w)
		gs.Reported = append(gs.Reported, a)
		return false, err
	})
	return gs, err
}
