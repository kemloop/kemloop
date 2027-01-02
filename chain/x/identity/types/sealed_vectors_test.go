package types_test

import (
	"bytes"
	"testing"

	"github.com/cloudflare/circl/sign/mldsa/mldsa65"

	"github.com/kemloop/kemloop/chain/internal/vectors"
)

// TestHelloVectors rebuilds the signature of every hello (KLHI) of
// spec/test-vectors/kemloop/sealed-v1.json with Cloudflare CIRCL: deterministic
// ML-DSA-65 over the 40 bytes before it and the conversation id (spec/05 §12.5).
func TestHelloVectors(t *testing.T) {
	hellos := vectors.Hellos(t)
	if len(hellos) == 0 {
		t.Fatal("no vectors")
	}
	for i, h := range hellos {
		var seed [mldsa65.SeedSize]byte
		copy(seed[:], h.DeviceSeed)
		pk, sk := mldsa65.NewKeyFromSeed(&seed)
		if raw, _ := pk.MarshalBinary(); !bytes.Equal(raw, h.DeviceKey) {
			t.Fatalf("hello %d: device key", i)
		}
		if len(h.KLHI) != 40+sigLen {
			t.Fatalf("hello %d: %d bytes", i, len(h.KLHI))
		}
		message := append(bytes.Clone(h.KLHI[:40]), h.Conversation...)
		signature := make([]byte, sigLen)
		if err := mldsa65.SignTo(sk, message, []byte("kemloop/hello/v1"), false, signature); err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(signature, h.KLHI[40:]) {
			t.Fatalf("hello %d: signature", i)
		}
	}
}
