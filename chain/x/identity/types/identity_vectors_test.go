package types_test

import (
	"bytes"
	"crypto/sha3"
	"testing"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"
	sdkmldsa65 "github.com/cosmos/cosmos-sdk/crypto/keys/mldsa65"
	"github.com/cosmos/cosmos-sdk/types/bech32"

	"github.com/kemloop/kemloop/chain/internal/vectors"
)

// TestIdentityVectors checks spec/test-vectors/kemloop/identity-v1.json with code
// that shares nothing with the Rust crates: Cloudflare CIRCL for ML-DSA-65 and
// the Cosmos SDK for account addresses.
func TestIdentityVectors(t *testing.T) {
	keys, sigs := vectors.Identity(t)
	if len(keys) == 0 || len(sigs) == 0 {
		t.Fatal("no vectors")
	}
	klvk := []byte{'K', 'L', 'V', 'K', 0x01, 0x01, 0x01}
	klik := []byte{'K', 'L', 'I', 'K', 0x01, 0x01, 0x01}
	for _, k := range keys {
		var seed [mldsa65.SeedSize]byte
		copy(seed[:], k.Seed)
		pk, _ := mldsa65.NewKeyFromSeed(&seed)
		raw, _ := pk.MarshalBinary()

		if !bytes.Equal(k.KLVK, append(append([]byte{}, klvk...), raw...)) {
			t.Errorf("seed %x: KLVK differs from CIRCL's public key", k.Seed)
		}
		if !bytes.Equal(k.KLIK, append(append([]byte{}, klik...), k.Seed...)) {
			t.Errorf("seed %x: KLIK is not prefix || seed", k.Seed)
		}
		if fp := sha3.Sum256(raw); !bytes.Equal(k.Fingerprint, fp[:]) {
			t.Errorf("seed %x: fingerprint differs", k.Seed)
		}

		// The chain account built from the same seed has the same address.
		priv, err := sdkmldsa65.GenPrivKeyFromSeed(k.Seed)
		if err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(priv.PubKey().Bytes(), raw) {
			t.Errorf("seed %x: Cosmos SDK key differs from CIRCL's", k.Seed)
		}
		addr := priv.PubKey().Address()
		if !bytes.Equal(addr, k.AddressHex) {
			t.Errorf("seed %x: address %x, vector %x", k.Seed, addr, k.AddressHex)
		}
		s, err := bech32.ConvertAndEncode("kem", addr)
		if err != nil || s != k.Address {
			t.Errorf("seed %x: bech32 %s, vector %s (%v)", k.Seed, s, k.Address, err)
		}
	}
	for _, s := range sigs {
		var seed [mldsa65.SeedSize]byte
		copy(seed[:], s.Seed)
		pk, sk := mldsa65.NewKeyFromSeed(&seed)
		sig := make([]byte, mldsa65.SignatureSize)
		if err := mldsa65.SignTo(sk, s.Message, s.Context, false, sig); err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(sig, s.Signature) {
			t.Errorf("%s: deterministic signature differs from CIRCL's", s.Description)
		}
		if !mldsa65.Verify(pk, s.Message, s.Context, s.Signature) {
			t.Errorf("%s: signature does not verify", s.Description)
		}
		if mldsa65.Verify(pk, s.Message, s.WrongContext, s.Signature) {
			t.Errorf("%s: signature verifies under the wrong context", s.Description)
		}
	}
}
