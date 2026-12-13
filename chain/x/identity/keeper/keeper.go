// Package keeper holds the state and the services of x/identity.
package keeper

import (
	"context"
	"errors"

	"cosmossdk.io/collections"
	"cosmossdk.io/core/address"
	storetypes "cosmossdk.io/core/store"

	"github.com/cosmos/cosmos-sdk/codec"

	"github.com/kemloop/kemloop/chain/x/identity/types"
)

// Keeper stores identities by address.
type Keeper struct {
	addressCodec address.Codec
	// authority may change the parameters (the governance module account).
	authority string

	Schema     collections.Schema
	Params     collections.Item[types.Params]
	Identities collections.Map[[]byte, types.Identity]
}

// NewKeeper creates the keeper.
func NewKeeper(cdc codec.BinaryCodec, storeService storetypes.KVStoreService, ac address.Codec, authority string) Keeper {
	sb := collections.NewSchemaBuilder(storeService)
	k := Keeper{
		addressCodec: ac,
		authority:    authority,
		Params:       collections.NewItem(sb, types.ParamsKey, "params", codec.CollValue[types.Params](cdc)),
		Identities:   collections.NewMap(sb, types.IdentitiesKey, "identities", collections.BytesKey, codec.CollValue[types.Identity](cdc)),
	}
	schema, err := sb.Build()
	if err != nil {
		panic(err)
	}
	k.Schema = schema
	return k
}

// Authority returns the account allowed to change the parameters.
func (k Keeper) Authority() string { return k.authority }

// AddressCodec returns the address codec.
func (k Keeper) AddressCodec() address.Codec { return k.addressCodec }

// Get returns the identity of an address, or types.ErrNotFound.
func (k Keeper) Get(ctx context.Context, addr []byte) (types.Identity, error) {
	id, err := k.Identities.Get(ctx, addr)
	if errors.Is(err, collections.ErrNotFound) {
		return types.Identity{}, types.ErrNotFound
	}
	return id, err
}

// InitGenesis loads the genesis state.
func (k Keeper) InitGenesis(ctx context.Context, gs types.GenesisState) error {
	if err := gs.Validate(k.addressCodec); err != nil {
		return err
	}
	if err := k.Params.Set(ctx, gs.Params); err != nil {
		return err
	}
	for _, id := range gs.Identities {
		addr, err := k.addressCodec.StringToBytes(id.Address)
		if err != nil {
			return err
		}
		if err := k.Identities.Set(ctx, addr, id); err != nil {
			return err
		}
	}
	return nil
}

// ExportGenesis writes the state out.
func (k Keeper) ExportGenesis(ctx context.Context) (*types.GenesisState, error) {
	params, err := k.Params.Get(ctx)
	if err != nil {
		return nil, err
	}
	gs := &types.GenesisState{Params: params}
	err = k.Identities.Walk(ctx, nil, func(_ []byte, id types.Identity) (bool, error) {
		gs.Identities = append(gs.Identities, id)
		return false, nil
	})
	return gs, err
}
