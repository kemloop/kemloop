package app_test

import (
	"bytes"
	"crypto/rand"
	"encoding/hex"
	"testing"
	"time"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"
	"github.com/stretchr/testify/require"

	sdk "github.com/cosmos/cosmos-sdk/types"
	authtypes "github.com/cosmos/cosmos-sdk/x/auth/types"
	govtypes "github.com/cosmos/cosmos-sdk/x/gov/types"

	"github.com/kemloop/kemloop/chain/app"
	"github.com/kemloop/kemloop/chain/internal/vectors"
	attkeeper "github.com/kemloop/kemloop/chain/x/attestations/keeper"
	atttypes "github.com/kemloop/kemloop/chain/x/attestations/types"
	idkeeper "github.com/kemloop/kemloop/chain/x/identity/keeper"
	idtypes "github.com/kemloop/kemloop/chain/x/identity/types"
)

type fixture struct {
	app *app.App
	ctx sdk.Context
	id  idtypes.MsgServer
	att atttypes.MsgServer
	idq idtypes.QueryServer
	atq atttypes.QueryServer
}

func setup(t *testing.T) fixture {
	t.Helper()
	a := app.Setup(t, false)
	// The attestation vector is dated 1 800 000 600.
	ctx := a.NewContext(false).WithBlockTime(time.Unix(1_800_000_700, 0)).WithBlockHeight(7)
	return fixture{
		app: a, ctx: ctx,
		id:  idkeeper.NewMsgServer(a.IdentityKeeper),
		att: attkeeper.NewMsgServer(a.AttestationsKeeper),
		idq: idkeeper.NewQueryServer(a.IdentityKeeper),
		atq: attkeeper.NewQueryServer(a.AttestationsKeeper),
	}
}

func bech(t *testing.T, addr []byte) string {
	t.Helper()
	s, err := sdk.Bech32ifyAddressBytes(app.AccountAddressPrefix, addr)
	require.NoError(t, err)
	return s
}

func newKey(t *testing.T) ([]byte, string) {
	t.Helper()
	pk, _, err := mldsa65.GenerateKey(rand.Reader)
	require.NoError(t, err)
	raw, _ := pk.MarshalBinary()
	return raw, bech(t, idtypes.AddressOf(raw))
}

func receiveKeys(t *testing.T) [][]byte {
	var out [][]byte
	for _, ek := range vectors.EncapsulationKeys(t) {
		out = append(out, append(append([]byte(nil), idtypes.ReceiveKeyPrefix...), ek...))
	}
	return out
}

func TestAddressPrefix(t *testing.T) {
	_, addr := newKey(t)
	require.Equal(t, "kem1", addr[:4])
	require.Equal(t, "utkem", sdk.DefaultBondDenom)
}

func TestIdentityLifecycle(t *testing.T) {
	f := setup(t)
	vk, owner := newKey(t)
	rks := receiveKeys(t)

	// The key must hash to the owner's address.
	otherVK, _ := newKey(t)
	_, err := f.id.Register(f.ctx, &idtypes.MsgRegister{Owner: owner, VerifyingKey: otherVK})
	require.ErrorIs(t, err, idtypes.ErrAddressMismatch)

	_, err = f.id.Register(f.ctx, &idtypes.MsgRegister{Owner: owner, VerifyingKey: vk, ReceiveKeys: rks[:1]})
	require.NoError(t, err)
	_, err = f.id.Register(f.ctx, &idtypes.MsgRegister{Owner: owner, VerifyingKey: vk})
	require.ErrorIs(t, err, idtypes.ErrAlreadyRegistered)

	res, err := f.idq.Identity(f.ctx, &idtypes.QueryIdentityRequest{Address: owner})
	require.NoError(t, err)
	require.Equal(t, vk, res.Identity.VerifyingKey)
	require.Equal(t, int64(7), res.Identity.RegisteredHeight)
	require.Len(t, res.Identity.ReceiveKeys, 1)

	_, err = f.id.SetReceiveKeys(f.ctx, &idtypes.MsgSetReceiveKeys{Owner: owner, ReceiveKeys: rks})
	require.NoError(t, err)
	bad := bytes.Clone(rks[0])
	bad[0] = 'X'
	_, err = f.id.SetReceiveKeys(f.ctx, &idtypes.MsgSetReceiveKeys{Owner: owner, ReceiveKeys: [][]byte{bad}})
	require.ErrorIs(t, err, idtypes.ErrInvalidReceiveKey)

	_, err = f.id.Revoke(f.ctx, &idtypes.MsgRevoke{Owner: owner})
	require.NoError(t, err)
	res, err = f.idq.Identity(f.ctx, &idtypes.QueryIdentityRequest{Address: owner})
	require.NoError(t, err)
	require.True(t, res.Identity.Revoked)
	require.Empty(t, res.Identity.ReceiveKeys)
	_, err = f.id.SetReceiveKeys(f.ctx, &idtypes.MsgSetReceiveKeys{Owner: owner, ReceiveKeys: rks[:1]})
	require.ErrorIs(t, err, idtypes.ErrRevoked)

	_, err = f.idq.Identity(f.ctx, &idtypes.QueryIdentityRequest{Address: bech(t, make([]byte, 20))})
	require.Error(t, err)
}

func TestIdentityParamsNeedGovernance(t *testing.T) {
	f := setup(t)
	_, owner := newKey(t)
	p := idtypes.Params{MaxReceiveKeys: 4}
	_, err := f.id.UpdateParams(f.ctx, &idtypes.MsgUpdateParams{Authority: owner, Params: p})
	require.ErrorIs(t, err, idtypes.ErrUnauthorized)
	gov := authtypes.NewModuleAddress(govtypes.ModuleName).String()
	_, err = f.id.UpdateParams(f.ctx, &idtypes.MsgUpdateParams{Authority: gov, Params: p})
	require.NoError(t, err)
	_, err = f.id.UpdateParams(f.ctx, &idtypes.MsgUpdateParams{Authority: gov, Params: idtypes.Params{}})
	require.ErrorIs(t, err, idtypes.ErrInvalidParams)
}

func TestSubmitAttestation(t *testing.T) {
	f := setup(t)
	att := vectors.Attestation(t)
	_, relayer := newKey(t)

	res, err := f.att.Submit(f.ctx, &atttypes.MsgSubmit{Submitter: relayer, Attestation: att})
	require.NoError(t, err)
	digest := hex.EncodeToString(res.Digest)

	_, err = f.att.Submit(f.ctx, &atttypes.MsgSubmit{Submitter: relayer, Attestation: att})
	require.ErrorIs(t, err, atttypes.ErrDuplicate)

	rec, err := f.atq.Record(f.ctx, &atttypes.QueryRecordRequest{Digest: digest})
	require.NoError(t, err)
	require.Equal(t, uint32(atttypes.KindCollected), rec.Record.Kind)
	require.Equal(t, relayer, rec.Record.Submitter)
	require.Equal(t, int64(7), rec.Record.Height)
	signer := att[7+1+64 : 7+1+64+20]
	require.Equal(t, bech(t, signer), rec.Record.Signer)

	byr, err := f.atq.ByReceipt(f.ctx, &atttypes.QueryByReceiptRequest{Receipt: hex.EncodeToString(rec.Record.Receipt)})
	require.NoError(t, err)
	require.Len(t, byr.Records, 1)

	bad := bytes.Clone(att)
	bad[len(bad)-1] ^= 1
	_, err = f.att.Submit(f.ctx, &atttypes.MsgSubmit{Submitter: relayer, Attestation: bad})
	require.Error(t, err)
}

func TestAttestationRules(t *testing.T) {
	att := vectors.Attestation(t)
	key := att[7+1+64+20 : 7+1+64+20+idtypes.VerifyingKeyLen]
	signer := bech(t, idtypes.AddressOf(key))
	_, relayer := newKey(t)

	// Too far in the future for the block time.
	f := setup(t)
	early := f.ctx.WithBlockTime(time.Unix(1_800_000_000, 0))
	_, err := f.att.Submit(early, &atttypes.MsgSubmit{Submitter: relayer, Attestation: att})
	require.ErrorIs(t, err, atttypes.ErrFutureTime)

	// A revoked signer cannot attest.
	_, err = f.id.Register(f.ctx, &idtypes.MsgRegister{Owner: signer, VerifyingKey: key})
	require.NoError(t, err)
	_, err = f.id.Revoke(f.ctx, &idtypes.MsgRevoke{Owner: signer})
	require.NoError(t, err)
	_, err = f.att.Submit(f.ctx, &atttypes.MsgSubmit{Submitter: relayer, Attestation: att})
	require.ErrorIs(t, err, atttypes.ErrSignerRevoked)
}

func TestBatches(t *testing.T) {
	f := setup(t)
	_, sub := newKey(t)
	leaves := [][32]byte{{1}, {2}, {3}}
	root := atttypes.MerkleRoot(leaves)

	r1, err := f.att.SubmitBatch(f.ctx, &atttypes.MsgSubmitBatch{Submitter: sub, Root: root[:], Count: 3})
	require.NoError(t, err)
	require.Equal(t, uint64(1), r1.Id)
	r2, err := f.att.SubmitBatch(f.ctx, &atttypes.MsgSubmitBatch{Submitter: sub, Root: root[:], Count: 3})
	require.NoError(t, err)
	require.Equal(t, uint64(2), r2.Id)
	_, err = f.att.SubmitBatch(f.ctx, &atttypes.MsgSubmitBatch{Submitter: sub, Root: root[:5], Count: 3})
	require.ErrorIs(t, err, atttypes.ErrInvalidBatch)
	_, err = f.att.SubmitBatch(f.ctx, &atttypes.MsgSubmitBatch{Submitter: sub, Root: root[:], Count: 0})
	require.ErrorIs(t, err, atttypes.ErrInvalidBatch)

	path := atttypes.MerklePath(leaves, 2)
	hexPath := make([]string, len(path))
	for i, p := range path {
		hexPath[i] = hex.EncodeToString(p[:])
	}
	ok, err := f.atq.VerifyInclusion(f.ctx, &atttypes.QueryVerifyInclusionRequest{
		BatchId: 1, Leaf: hex.EncodeToString(leaves[2][:]), Index: 2, Path: hexPath,
	})
	require.NoError(t, err)
	require.True(t, ok.Included)
	ok, err = f.atq.VerifyInclusion(f.ctx, &atttypes.QueryVerifyInclusionRequest{
		BatchId: 1, Leaf: hex.EncodeToString(leaves[1][:]), Index: 2, Path: hexPath,
	})
	require.NoError(t, err)
	require.False(t, ok.Included)
}

func TestGenesisRoundTrip(t *testing.T) {
	f := setup(t)
	vk, owner := newKey(t)
	_, err := f.id.Register(f.ctx, &idtypes.MsgRegister{Owner: owner, VerifyingKey: vk, ReceiveKeys: receiveKeys(t)[:1]})
	require.NoError(t, err)
	_, err = f.att.Submit(f.ctx, &atttypes.MsgSubmit{Submitter: owner, Attestation: vectors.Attestation(t)})
	require.NoError(t, err)
	root := atttypes.MerkleRoot([][32]byte{{9}})
	_, err = f.att.SubmitBatch(f.ctx, &atttypes.MsgSubmitBatch{Submitter: owner, Root: root[:], Count: 1})
	require.NoError(t, err)

	idgs, err := f.app.IdentityKeeper.ExportGenesis(f.ctx)
	require.NoError(t, err)
	require.NoError(t, idgs.Validate(f.app.IdentityKeeper.AddressCodec()))
	require.Len(t, idgs.Identities, 1)
	atgs, err := f.app.AttestationsKeeper.ExportGenesis(f.ctx)
	require.NoError(t, err)
	require.NoError(t, atgs.Validate(f.app.AttestationsKeeper.AddressCodec()))
	require.Len(t, atgs.Records, 1)
	require.Len(t, atgs.Batches, 1)

	g := setup(t)
	require.NoError(t, g.app.IdentityKeeper.InitGenesis(g.ctx, *idgs))
	require.NoError(t, g.app.AttestationsKeeper.InitGenesis(g.ctx, *atgs))
	r, err := g.att.SubmitBatch(g.ctx, &atttypes.MsgSubmitBatch{Submitter: owner, Root: root[:], Count: 1})
	require.NoError(t, err)
	require.Equal(t, uint64(2), r.Id, "batch ids continue after import")
}
