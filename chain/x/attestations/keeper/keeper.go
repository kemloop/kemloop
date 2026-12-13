// Package keeper holds the state and the services of x/attestations.
package keeper

import (
	"context"
	"errors"

	"cosmossdk.io/collections"
	"cosmossdk.io/core/address"
	storetypes "cosmossdk.io/core/store"

	"github.com/cosmos/cosmos-sdk/codec"

	"github.com/kemloop/kemloop/chain/x/attestations/types"
	identitytypes "github.com/kemloop/kemloop/chain/x/identity/types"
)

// IdentityKeeper is the part of x/identity that this module reads.
type IdentityKeeper interface {
	Get(ctx context.Context, addr []byte) (identitytypes.Identity, error)
}

// Keeper stores verified attestations and batch roots.
type Keeper struct {
	addressCodec address.Codec
	authority    string
	identities   IdentityKeeper

	Schema    collections.Schema
	Params    collections.Item[types.Params]
	Records   collections.Map[[]byte, types.Record]
	ByReceipt collections.KeySet[collections.Pair[[]byte, []byte]]
	Batches   collections.Map[uint64, types.Batch]
	BatchSeq  collections.Sequence
}

// NewKeeper creates the keeper.
func NewKeeper(cdc codec.BinaryCodec, storeService storetypes.KVStoreService, ac address.Codec, authority string, ik IdentityKeeper) Keeper {
	sb := collections.NewSchemaBuilder(storeService)
	k := Keeper{
		addressCodec: ac,
		authority:    authority,
		identities:   ik,
		Params:       collections.NewItem(sb, types.ParamsKey, "params", codec.CollValue[types.Params](cdc)),
		Records:      collections.NewMap(sb, types.RecordsKey, "records", collections.BytesKey, codec.CollValue[types.Record](cdc)),
		ByReceipt:    collections.NewKeySet(sb, types.ByReceiptKey, "by_receipt", collections.PairKeyCodec(collections.BytesKey, collections.BytesKey)),
		Batches:      collections.NewMap(sb, types.BatchesKey, "batches", collections.Uint64Key, codec.CollValue[types.Batch](cdc)),
		BatchSeq:     collections.NewSequence(sb, types.BatchSeqKey, "batch_seq"),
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

// RecordsForReceipt returns the records stored for a receipt digest.
func (k Keeper) RecordsForReceipt(ctx context.Context, receipt []byte) ([]types.Record, error) {
	var out []types.Record
	rng := collections.NewPrefixedPairRange[[]byte, []byte](receipt)
	err := k.ByReceipt.Walk(ctx, rng, func(key collections.Pair[[]byte, []byte]) (bool, error) {
		r, err := k.Records.Get(ctx, key.K2())
		if err != nil {
			return true, err
		}
		out = append(out, r)
		return false, nil
	})
	return out, err
}

// GetRecord returns a record, or types.ErrNotFound.
func (k Keeper) GetRecord(ctx context.Context, digest []byte) (types.Record, error) {
	r, err := k.Records.Get(ctx, digest)
	if errors.Is(err, collections.ErrNotFound) {
		return types.Record{}, types.ErrNotFound
	}
	return r, err
}

// GetBatch returns a batch, or types.ErrNotFound.
func (k Keeper) GetBatch(ctx context.Context, id uint64) (types.Batch, error) {
	b, err := k.Batches.Get(ctx, id)
	if errors.Is(err, collections.ErrNotFound) {
		return types.Batch{}, types.ErrNotFound
	}
	return b, err
}

func (k Keeper) putRecord(ctx context.Context, r types.Record) error {
	if err := k.Records.Set(ctx, r.Digest, r); err != nil {
		return err
	}
	if r.Kind == uint32(types.KindRelease) {
		return nil // releases are not about a receipt
	}
	return k.ByReceipt.Set(ctx, collections.Join(r.Receipt, r.Digest))
}

// InitGenesis loads the genesis state.
func (k Keeper) InitGenesis(ctx context.Context, gs types.GenesisState) error {
	if err := gs.Validate(k.addressCodec); err != nil {
		return err
	}
	if err := k.Params.Set(ctx, gs.Params); err != nil {
		return err
	}
	for _, r := range gs.Records {
		if err := k.putRecord(ctx, r); err != nil {
			return err
		}
	}
	for _, b := range gs.Batches {
		if err := k.Batches.Set(ctx, b.Id, b); err != nil {
			return err
		}
	}
	return k.BatchSeq.Set(ctx, uint64(len(gs.Batches)))
}

// ExportGenesis writes the state out.
func (k Keeper) ExportGenesis(ctx context.Context) (*types.GenesisState, error) {
	params, err := k.Params.Get(ctx)
	if err != nil {
		return nil, err
	}
	gs := &types.GenesisState{Params: params}
	if err := k.Records.Walk(ctx, nil, func(_ []byte, r types.Record) (bool, error) {
		gs.Records = append(gs.Records, r)
		return false, nil
	}); err != nil {
		return nil, err
	}
	err = k.Batches.Walk(ctx, nil, func(_ uint64, b types.Batch) (bool, error) {
		gs.Batches = append(gs.Batches, b)
		return false, nil
	})
	return gs, err
}
