package keeper

import (
	"bytes"
	"context"
	"encoding/hex"
	"errors"
	"strconv"

	errorsmod "cosmossdk.io/errors"

	sdk "github.com/cosmos/cosmos-sdk/types"

	"github.com/kemloop/kemloop/chain/x/attestations/types"
	identitytypes "github.com/kemloop/kemloop/chain/x/identity/types"
)

// Event types and attributes emitted by the module.
const (
	EventRecorded      = "kemloop.attestations.recorded"
	EventBatch         = "kemloop.attestations.batch"
	AttributeDigest    = "digest"
	AttributeKind      = "kind"
	AttributeSubject   = "subject"
	AttributeReceipt   = "receipt"
	AttributeSigner    = "signer"
	AttributeBatchID   = "id"
	AttributeRoot      = "root"
	AttributeCount     = "count"
	AttributeSubmitter = "submitter"
)

type msgServer struct{ k Keeper }

// NewMsgServer returns the transaction service.
func NewMsgServer(k Keeper) types.MsgServer { return msgServer{k} }

var _ types.MsgServer = msgServer{}

// Submit verifies an attestation and stores it. Any account may relay an
// attestation: the signature inside it, not the transaction, shows who made
// the statement.
func (s msgServer) Submit(ctx context.Context, msg *types.MsgSubmit) (*types.MsgSubmitResponse, error) {
	if _, err := s.k.addressCodec.StringToBytes(msg.Submitter); err != nil {
		return nil, errorsmod.Wrap(types.ErrUnauthorized, err.Error())
	}
	params, err := s.k.Params.Get(ctx)
	if err != nil {
		return nil, err
	}
	a, err := types.ParseAttestation(msg.Attestation)
	if err != nil {
		return nil, err
	}
	sdkCtx := sdk.UnwrapSDKContext(ctx)
	if now := sdkCtx.BlockTime().Unix(); now >= 0 && a.Time > uint64(now)+params.MaxFutureSkew {
		return nil, errorsmod.Wrapf(types.ErrFutureTime, "time %d, block time %d", a.Time, now)
	}
	// A registered signer must still be active and use its registered key.
	switch id, err := s.k.identities.Get(ctx, a.Signer[:]); {
	case errors.Is(err, identitytypes.ErrNotFound):
	case err != nil:
		return nil, err
	case id.Revoked:
		return nil, types.ErrSignerRevoked
	case !bytes.Equal(id.VerifyingKey, a.SignerKey):
		return nil, types.ErrSignerKey
	}
	if has, err := s.k.Records.Has(ctx, a.Digest[:]); err != nil {
		return nil, err
	} else if has {
		return nil, types.ErrDuplicate
	}
	signer, err := s.k.addressCodec.BytesToString(a.Signer[:])
	if err != nil {
		return nil, err
	}
	// ML-DSA signatures are randomised, so one statement can come in many
	// encodings: keep one per (receipt, kind, signer).
	if a.Kind != types.KindRelease {
		existing, err := s.k.RecordsForReceipt(ctx, a.Receipt[:])
		if err != nil {
			return nil, err
		}
		for _, r := range existing {
			if r.Kind == uint32(a.Kind) && r.Signer == signer {
				return nil, errorsmod.Wrap(types.ErrDuplicate, "same signer, kind and receipt")
			}
		}
	}
	rec := types.Record{
		Digest:    a.Digest[:],
		Kind:      uint32(a.Kind),
		Subject:   a.Subject[:],
		Receipt:   a.Receipt[:],
		Signer:    signer,
		Time:      a.Time,
		Height:    sdkCtx.BlockHeight(),
		Submitter: msg.Submitter,
	}
	if err := s.k.putRecord(ctx, rec); err != nil {
		return nil, err
	}
	sdkCtx.EventManager().EmitEvent(sdk.NewEvent(EventRecorded,
		sdk.NewAttribute(AttributeDigest, hex.EncodeToString(rec.Digest)),
		sdk.NewAttribute(AttributeKind, strconv.FormatUint(uint64(rec.Kind), 10)),
		sdk.NewAttribute(AttributeSubject, hex.EncodeToString(rec.Subject)),
		sdk.NewAttribute(AttributeReceipt, hex.EncodeToString(rec.Receipt)),
		sdk.NewAttribute(AttributeSigner, signer),
		sdk.NewAttribute(AttributeSubmitter, msg.Submitter),
	))
	return &types.MsgSubmitResponse{Digest: rec.Digest}, nil
}

// SubmitBatch stores a Merkle root. The submitter's transaction signature is
// the batch signature.
func (s msgServer) SubmitBatch(ctx context.Context, msg *types.MsgSubmitBatch) (*types.MsgSubmitBatchResponse, error) {
	if _, err := s.k.addressCodec.StringToBytes(msg.Submitter); err != nil {
		return nil, errorsmod.Wrap(types.ErrUnauthorized, err.Error())
	}
	params, err := s.k.Params.Get(ctx)
	if err != nil {
		return nil, err
	}
	if len(msg.Root) != 32 {
		return nil, errorsmod.Wrap(types.ErrInvalidBatch, "root must be 32 bytes")
	}
	if msg.Count == 0 || msg.Count > params.MaxBatchCount {
		return nil, errorsmod.Wrapf(types.ErrInvalidBatch, "count must be in 1..%d", params.MaxBatchCount)
	}
	id, err := s.k.BatchSeq.Next(ctx)
	if err != nil {
		return nil, err
	}
	id++ // Next returns the previous value; ids start at 1
	sdkCtx := sdk.UnwrapSDKContext(ctx)
	b := types.Batch{Id: id, Submitter: msg.Submitter, Root: msg.Root, Count: msg.Count, Height: sdkCtx.BlockHeight()}
	if err := s.k.Batches.Set(ctx, id, b); err != nil {
		return nil, err
	}
	sdkCtx.EventManager().EmitEvent(sdk.NewEvent(EventBatch,
		sdk.NewAttribute(AttributeBatchID, strconv.FormatUint(id, 10)),
		sdk.NewAttribute(AttributeRoot, hex.EncodeToString(msg.Root)),
		sdk.NewAttribute(AttributeCount, strconv.FormatUint(uint64(msg.Count), 10)),
		sdk.NewAttribute(AttributeSubmitter, msg.Submitter),
	))
	return &types.MsgSubmitBatchResponse{Id: id}, nil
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
