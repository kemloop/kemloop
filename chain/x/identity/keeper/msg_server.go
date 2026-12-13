package keeper

import (
	"bytes"
	"context"
	"strconv"

	errorsmod "cosmossdk.io/errors"

	sdk "github.com/cosmos/cosmos-sdk/types"

	"github.com/kemloop/kemloop/chain/x/identity/types"
)

// Event types and attributes emitted by the module.
const (
	EventRegistered     = "kemloop.identity.registered"
	EventReceiveKeysSet = "kemloop.identity.receive_keys_set"
	EventRevoked        = "kemloop.identity.revoked"
	AttributeAddress    = "address"
	AttributeKeyCount   = "receive_keys"
)

type msgServer struct{ k Keeper }

// NewMsgServer returns the transaction service.
func NewMsgServer(k Keeper) types.MsgServer { return msgServer{k} }

var _ types.MsgServer = msgServer{}

func (s msgServer) owner(ctx context.Context, owner string) ([]byte, types.Params, error) {
	addr, err := s.k.addressCodec.StringToBytes(owner)
	if err != nil {
		return nil, types.Params{}, errorsmod.Wrap(types.ErrUnauthorized, err.Error())
	}
	params, err := s.k.Params.Get(ctx)
	return addr, params, err
}

// Register records a new identity. The owner signs the transaction, so the
// chain already knows the owner holds the key behind the address; the key is
// sent in full so that others can verify the owner's signatures.
func (s msgServer) Register(ctx context.Context, msg *types.MsgRegister) (*types.MsgRegisterResponse, error) {
	addr, params, err := s.owner(ctx, msg.Owner)
	if err != nil {
		return nil, err
	}
	if err := types.ValidateVerifyingKey(msg.VerifyingKey); err != nil {
		return nil, err
	}
	if !bytes.Equal(addr, types.AddressOf(msg.VerifyingKey)) {
		return nil, types.ErrAddressMismatch
	}
	if err := types.ValidateReceiveKeys(msg.ReceiveKeys, params.MaxReceiveKeys); err != nil {
		return nil, err
	}
	if has, err := s.k.Identities.Has(ctx, addr); err != nil {
		return nil, err
	} else if has {
		return nil, types.ErrAlreadyRegistered
	}
	sdkCtx := sdk.UnwrapSDKContext(ctx)
	id := types.Identity{
		Address:          msg.Owner,
		VerifyingKey:     msg.VerifyingKey,
		ReceiveKeys:      msg.ReceiveKeys,
		RegisteredHeight: sdkCtx.BlockHeight(),
	}
	if err := s.k.Identities.Set(ctx, addr, id); err != nil {
		return nil, err
	}
	sdkCtx.EventManager().EmitEvent(sdk.NewEvent(EventRegistered,
		sdk.NewAttribute(AttributeAddress, msg.Owner),
		sdk.NewAttribute(AttributeKeyCount, strconv.Itoa(len(msg.ReceiveKeys))),
	))
	return &types.MsgRegisterResponse{}, nil
}

// SetReceiveKeys replaces the published receive keys.
func (s msgServer) SetReceiveKeys(ctx context.Context, msg *types.MsgSetReceiveKeys) (*types.MsgSetReceiveKeysResponse, error) {
	addr, params, err := s.owner(ctx, msg.Owner)
	if err != nil {
		return nil, err
	}
	id, err := s.k.Get(ctx, addr)
	if err != nil {
		return nil, err
	}
	if id.Revoked {
		return nil, types.ErrRevoked
	}
	if err := types.ValidateReceiveKeys(msg.ReceiveKeys, params.MaxReceiveKeys); err != nil {
		return nil, err
	}
	id.ReceiveKeys = msg.ReceiveKeys
	if err := s.k.Identities.Set(ctx, addr, id); err != nil {
		return nil, err
	}
	sdk.UnwrapSDKContext(ctx).EventManager().EmitEvent(sdk.NewEvent(EventReceiveKeysSet,
		sdk.NewAttribute(AttributeAddress, msg.Owner),
		sdk.NewAttribute(AttributeKeyCount, strconv.Itoa(len(msg.ReceiveKeys))),
	))
	return &types.MsgSetReceiveKeysResponse{}, nil
}

// Revoke marks the identity as revoked and drops its receive keys.
func (s msgServer) Revoke(ctx context.Context, msg *types.MsgRevoke) (*types.MsgRevokeResponse, error) {
	addr, _, err := s.owner(ctx, msg.Owner)
	if err != nil {
		return nil, err
	}
	id, err := s.k.Get(ctx, addr)
	if err != nil {
		return nil, err
	}
	if id.Revoked {
		return nil, types.ErrRevoked
	}
	id.Revoked = true
	id.ReceiveKeys = nil
	if err := s.k.Identities.Set(ctx, addr, id); err != nil {
		return nil, err
	}
	sdk.UnwrapSDKContext(ctx).EventManager().EmitEvent(sdk.NewEvent(EventRevoked,
		sdk.NewAttribute(AttributeAddress, msg.Owner),
	))
	return &types.MsgRevokeResponse{}, nil
}

// UpdateParams changes the parameters; only the authority may call it.
func (s msgServer) UpdateParams(ctx context.Context, msg *types.MsgUpdateParams) (*types.MsgUpdateParamsResponse, error) {
	if msg.Authority != s.k.authority {
		return nil, errorsmod.Wrapf(types.ErrUnauthorized, "expected %s, got %s", s.k.authority, msg.Authority)
	}
	if err := msg.Params.Validate(); err != nil {
		return nil, err
	}
	if err := s.k.Params.Set(ctx, msg.Params); err != nil {
		return nil, err
	}
	return &types.MsgUpdateParamsResponse{}, nil
}
