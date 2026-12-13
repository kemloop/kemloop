package keeper

import (
	"context"
	"encoding/hex"
	"errors"

	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/status"

	"github.com/kemloop/kemloop/chain/x/attestations/types"
)

type queryServer struct{ k Keeper }

// NewQueryServer returns the query service.
func NewQueryServer(k Keeper) types.QueryServer { return queryServer{k} }

var _ types.QueryServer = queryServer{}

func digest32(s string) ([32]byte, error) {
	var d [32]byte
	b, err := hex.DecodeString(s)
	if err != nil || len(b) != 32 {
		return d, status.Errorf(codes.InvalidArgument, "%q is not 64 hex characters", s)
	}
	copy(d[:], b)
	return d, nil
}

func notFound(err error) error {
	if errors.Is(err, types.ErrNotFound) {
		return status.Error(codes.NotFound, err.Error())
	}
	return err
}

func (q queryServer) Record(ctx context.Context, req *types.QueryRecordRequest) (*types.QueryRecordResponse, error) {
	if req == nil {
		return nil, status.Error(codes.InvalidArgument, "empty request")
	}
	d, err := digest32(req.Digest)
	if err != nil {
		return nil, err
	}
	r, err := q.k.GetRecord(ctx, d[:])
	if err != nil {
		return nil, notFound(err)
	}
	return &types.QueryRecordResponse{Record: r}, nil
}

func (q queryServer) ByReceipt(ctx context.Context, req *types.QueryByReceiptRequest) (*types.QueryByReceiptResponse, error) {
	if req == nil {
		return nil, status.Error(codes.InvalidArgument, "empty request")
	}
	d, err := digest32(req.Receipt)
	if err != nil {
		return nil, err
	}
	rs, err := q.k.RecordsForReceipt(ctx, d[:])
	if err != nil {
		return nil, err
	}
	return &types.QueryByReceiptResponse{Records: rs}, nil
}

func (q queryServer) Batch(ctx context.Context, req *types.QueryBatchRequest) (*types.QueryBatchResponse, error) {
	if req == nil {
		return nil, status.Error(codes.InvalidArgument, "empty request")
	}
	b, err := q.k.GetBatch(ctx, req.Id)
	if err != nil {
		return nil, notFound(err)
	}
	return &types.QueryBatchResponse{Batch: b}, nil
}

func (q queryServer) VerifyInclusion(ctx context.Context, req *types.QueryVerifyInclusionRequest) (*types.QueryVerifyInclusionResponse, error) {
	if req == nil {
		return nil, status.Error(codes.InvalidArgument, "empty request")
	}
	b, err := q.k.GetBatch(ctx, req.BatchId)
	if err != nil {
		return nil, notFound(err)
	}
	leaf, err := digest32(req.Leaf)
	if err != nil {
		return nil, err
	}
	if len(req.Path) > 64 {
		return nil, status.Error(codes.InvalidArgument, "path too long")
	}
	path := make([][32]byte, len(req.Path))
	for i, p := range req.Path {
		if path[i], err = digest32(p); err != nil {
			return nil, err
		}
	}
	var root [32]byte
	copy(root[:], b.Root)
	return &types.QueryVerifyInclusionResponse{
		Included: types.VerifyMerklePath(root, leaf, req.Index, b.Count, path),
	}, nil
}

func (q queryServer) Params(ctx context.Context, _ *types.QueryParamsRequest) (*types.QueryParamsResponse, error) {
	p, err := q.k.Params.Get(ctx)
	if err != nil {
		return nil, err
	}
	return &types.QueryParamsResponse{Params: p}, nil
}
