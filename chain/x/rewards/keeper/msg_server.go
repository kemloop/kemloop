package keeper

import (
	"context"

	errorsmod "cosmossdk.io/errors"

	"github.com/kemloop/kemloop/chain/x/rewards/types"
)

type msgServer struct{ k Keeper }

// NewMsgServer returns the transaction service.
func NewMsgServer(k Keeper) types.MsgServer { return msgServer{k} }

var _ types.MsgServer = msgServer{}

// Report counts a node as on in the current period.
func (m msgServer) Report(ctx context.Context, msg *types.MsgReport) (*types.MsgReportResponse, error) {
	wallet, err := m.k.addressCodec.StringToBytes(msg.Wallet)
	if err != nil {
		return nil, err
	}
	s, err := m.k.State.Get(ctx)
	if err != nil {
		return nil, err
	}
	if msg.Period != s.Period {
		return nil, errorsmod.Wrapf(types.ErrWrongPeriod, "it names %d, the current one is %d", msg.Period, s.Period)
	}
	done, err := m.k.Reported.Has(ctx, wallet)
	if err != nil {
		return nil, err
	}
	if done {
		return nil, types.ErrDuplicate
	}
	return &types.MsgReportResponse{}, m.k.Reported.Set(ctx, wallet)
}

// SetWanted changes how many nodes are wanted.
func (m msgServer) SetWanted(ctx context.Context, msg *types.MsgSetWanted) (*types.MsgSetWantedResponse, error) {
	p, err := m.k.Params.Get(ctx)
	if err != nil {
		return nil, err
	}
	if p.Operator == "" || msg.Operator != p.Operator {
		return nil, types.ErrUnauthorized
	}
	if msg.Wanted > types.MaxWanted {
		return nil, types.ErrInvalidWanted
	}
	s, err := m.k.State.Get(ctx)
	if err != nil {
		return nil, err
	}
	s.Wanted = msg.Wanted
	return &types.MsgSetWantedResponse{}, m.k.State.Set(ctx, s)
}
