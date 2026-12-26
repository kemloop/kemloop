package keeper

import (
	"context"

	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/status"

	"cosmossdk.io/collections"

	"github.com/kemloop/kemloop/chain/x/rewards/types"
)

type queryServer struct{ k Keeper }

// NewQueryServer returns the query service.
func NewQueryServer(k Keeper) types.QueryServer { return queryServer{k} }

var _ types.QueryServer = queryServer{}

// Status returns the state of the rewards, and of a wallet if it is named.
func (q queryServer) Status(ctx context.Context, req *types.QueryStatusRequest) (*types.QueryStatusResponse, error) {
	if req == nil {
		return nil, status.Error(codes.InvalidArgument, "empty request")
	}
	r := &types.QueryStatusResponse{Fund: q.k.Fund(ctx)}
	var err error
	if r.Params, err = q.k.Params.Get(ctx); err != nil {
		return nil, err
	}
	if r.State, err = q.k.State.Get(ctx); err != nil {
		return nil, err
	}
	newest := new(collections.Range[uint64]).Descending()
	if err = q.k.Results.Walk(ctx, newest, func(_ uint64, v types.PeriodResult) (bool, error) {
		r.Results = append(r.Results, v)
		return false, nil
	}); err != nil {
		return nil, err
	}
	wallets, err := q.k.reporters(ctx)
	if err != nil {
		return nil, err
	}
	r.Nodes = uint64(len(wallets))
	if req.Wallet == "" {
		return r, nil
	}
	wallet, err := q.k.addressCodec.StringToBytes(req.Wallet)
	if err != nil {
		return nil, status.Error(codes.InvalidArgument, err.Error())
	}
	if r.Earned, err = q.k.earned(ctx, wallet); err != nil {
		return nil, err
	}
	r.Reported, err = q.k.Reported.Has(ctx, wallet)
	return r, err
}
