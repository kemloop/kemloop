package types_test

import (
	"bytes"
	"testing"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"

	"github.com/kemloop/kemloop/chain/internal/vectors"
	"github.com/kemloop/kemloop/chain/x/identity/types"
)

func klpk(ek []byte) []byte { return append(append([]byte(nil), types.ReceiveKeyPrefix...), ek...) }

func TestAddressMatchesRust(t *testing.T) {
	// The KLAT vector carries the signer's address (as computed by
	// pq_crypto::Address) and key; the key comes from seed [0xb0; 32].
	att := vectors.Attestation(t)
	signer := att[7+1+32+32 : 7+1+32+32+20]
	key := att[7+1+32+32+20 : 7+1+32+32+20+types.VerifyingKeyLen]
	if !bytes.Equal(types.AddressOf(key), signer) {
		t.Fatal("Go and Rust derive different addresses")
	}
	var seed [32]byte
	for i := range seed {
		seed[i] = 0xb0
	}
	pk, _ := mldsa65.NewKeyFromSeed(&seed)
	raw, _ := pk.MarshalBinary()
	if !bytes.Equal(raw, key) {
		t.Fatal("circl and libcrux derive different ML-DSA-65 keys from the same seed")
	}
}

func TestReceiveKeys(t *testing.T) {
	eks := vectors.EncapsulationKeys(t)
	if len(eks) < 2 {
		t.Fatal("need two vectors")
	}
	good := klpk(eks[0])
	if err := types.ValidateReceiveKey(good); err != nil {
		t.Fatalf("valid key rejected: %v", err)
	}
	bad := bytes.Clone(good)
	bad[3] = 'X'
	if types.ValidateReceiveKey(bad) == nil {
		t.Fatal("wrong magic accepted")
	}
	if types.ValidateReceiveKey(good[:len(good)-1]) == nil {
		t.Fatal("short key accepted")
	}
	// A coefficient >= q (0xFFF) breaks the FIPS 203 modulus check.
	bad = bytes.Clone(good)
	bad[7], bad[8] = 0xff, 0xff
	if types.ValidateReceiveKey(bad) == nil {
		t.Fatal("key failing the modulus check accepted")
	}
	if err := types.ValidateReceiveKeys([][]byte{good, klpk(eks[1])}, 2); err != nil {
		t.Fatal(err)
	}
	if types.ValidateReceiveKeys([][]byte{good, good}, 4) == nil {
		t.Fatal("duplicate accepted")
	}
	if types.ValidateReceiveKeys([][]byte{good, klpk(eks[1])}, 1) == nil {
		t.Fatal("limit ignored")
	}
}
