package types_test

import (
	"bytes"
	"crypto/sha3"
	"testing"

	"github.com/kemloop/kemloop/chain/internal/vectors"
	"github.com/kemloop/kemloop/chain/x/attestations/types"
)

func TestParseRustVector(t *testing.T) {
	b := vectors.Attestation(t)
	a, err := types.ParseAttestation(b)
	if err != nil {
		t.Fatalf("vector rejected: %v", err)
	}
	if a.Kind != types.KindCollected || a.Time != 1_800_000_600 {
		t.Fatalf("got kind %d time %d", a.Kind, a.Time)
	}
	if a.Digest != sha3.Sum256(b) {
		t.Fatal("digest is not SHA3-256 of the encoding")
	}
}

func TestParseRejectsTampering(t *testing.T) {
	b := vectors.Attestation(t)
	cases := map[string]func([]byte) []byte{
		"magic":     func(x []byte) []byte { x[0] = 'X'; return x },
		"kind":      func(x []byte) []byte { x[7] = 0x03; return x },
		"subject":   func(x []byte) []byte { x[8] ^= 1; return x },
		"signer":    func(x []byte) []byte { x[7+1+64] ^= 1; return x },
		"time":      func(x []byte) []byte { x[types.SignedLen-1] ^= 1; return x },
		"signature": func(x []byte) []byte { x[len(x)-40] ^= 1; return x },
		"short":     func(x []byte) []byte { return x[:len(x)-1] },
		"long":      func(x []byte) []byte { return append(x, 0) },
	}
	for name, mutate := range cases {
		if _, err := types.ParseAttestation(mutate(bytes.Clone(b))); err == nil {
			t.Errorf("%s: tampered attestation accepted", name)
		}
	}
}
