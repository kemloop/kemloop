package types

import (
	"bytes"
	"crypto/sha256"
	"crypto/sha3"
	"encoding/binary"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"

	errorsmod "cosmossdk.io/errors"
)

// Attestation kinds (spec/04-attestations.md).
const (
	KindCollected uint8 = 0x01
	KindExpired   uint8 = 0x02
	KindRelease   uint8 = 0x10
)

// Sizes of the KLAT encoding.
const (
	prefixLen       = 7
	verifyingKeyLen = mldsa65.PublicKeySize // 1952
	signatureLen    = mldsa65.SignatureSize // 3309
	addressLen      = 20
	// SignedLen is the length of the signed part of an attestation.
	SignedLen = prefixLen + 1 + 32 + 32 + addressLen + verifyingKeyLen + 8
	// AttestationLen is the length of an encoded attestation.
	AttestationLen = SignedLen + signatureLen
)

// AttestationPrefix is "KLAT" ‖ version 0x01 ‖ suite 0x0101 (ML-DSA-65).
var AttestationPrefix = []byte{'K', 'L', 'A', 'T', 0x01, 0x01, 0x01}

// AttestationContext is the ML-DSA-65 context string of attestations.
var AttestationContext = []byte("kemloop/attestation/v1")

// Attestation is a parsed and verified KLAT attestation.
type Attestation struct {
	Kind      uint8
	Subject   [32]byte
	Receipt   [32]byte
	Signer    [addressLen]byte
	SignerKey []byte
	Time      uint64
	// Digest is SHA3-256 of the whole encoding: the record key and the leaf
	// of batch trees.
	Digest [32]byte
}

// ParseAttestation decodes an attestation and verifies its signature, with
// the same rules as packet::Attestation::from_bytes in crates/packet.
func ParseAttestation(b []byte) (*Attestation, error) {
	if len(b) != AttestationLen {
		return nil, errorsmod.Wrapf(ErrMalformed, "got %d bytes, want %d", len(b), AttestationLen)
	}
	if !bytes.Equal(b[:prefixLen], AttestationPrefix) {
		return nil, errorsmod.Wrap(ErrMalformed, "not a KLAT v1 ML-DSA-65 attestation")
	}
	a := &Attestation{Kind: b[prefixLen]}
	switch a.Kind {
	case KindCollected, KindExpired, KindRelease:
	default:
		return nil, errorsmod.Wrapf(ErrMalformed, "unknown kind 0x%02x", a.Kind)
	}
	off := prefixLen + 1
	off += copy(a.Subject[:], b[off:off+32])
	off += copy(a.Receipt[:], b[off:off+32])
	off += copy(a.Signer[:], b[off:off+addressLen])
	a.SignerKey = append([]byte(nil), b[off:off+verifyingKeyLen]...)
	off += verifyingKeyLen
	a.Time = binary.BigEndian.Uint64(b[off : off+8])
	off += 8

	sum := sha256.Sum256(a.SignerKey)
	if !bytes.Equal(sum[:addressLen], a.Signer[:]) {
		return nil, errorsmod.Wrap(ErrMalformed, "signer does not match signer_key")
	}
	var pk mldsa65.PublicKey
	if err := pk.UnmarshalBinary(a.SignerKey); err != nil {
		return nil, errorsmod.Wrap(ErrMalformed, err.Error())
	}
	if !mldsa65.Verify(&pk, b[:off], AttestationContext, b[off:]) {
		return nil, ErrBadSignature
	}
	a.Digest = sha3.Sum256(b)
	return a, nil
}
