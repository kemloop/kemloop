// Package vectors loads the shared test vectors in spec/test-vectors, so the
// Go code is checked against the same bytes as the Rust crates.
package vectors

import (
	"encoding/hex"
	"encoding/json"
	"os"
	"path/filepath"
	"runtime"
	"testing"
)

// Dir is the absolute path of spec/test-vectors/kemloop.
func Dir() string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Join(filepath.Dir(file), "..", "..", "..", "spec", "test-vectors", "kemloop")
}

func load(t testing.TB, name string, v any) {
	t.Helper()
	b, err := os.ReadFile(filepath.Join(Dir(), name))
	if err != nil {
		t.Fatalf("reading %s: %v", name, err)
	}
	if err := json.Unmarshal(b, v); err != nil {
		t.Fatalf("parsing %s: %v", name, err)
	}
}

func unhex(t testing.TB, s string) []byte {
	t.Helper()
	b, err := hex.DecodeString(s)
	if err != nil {
		t.Fatalf("bad hex: %v", err)
	}
	return b
}

// Attestation returns the KLAT vector of packet-v1.json. It is a "collected"
// attestation signed by the identity with seed [0xb0; 32] at time
// 1 800 000 600.
func Attestation(t testing.TB) []byte {
	var v struct {
		Attestation struct {
			Bytes string `json:"bytes"`
		} `json:"attestation"`
	}
	load(t, "packet-v1.json", &v)
	return unhex(t, v.Attestation.Bytes)
}

// EncapsulationKeys returns the raw ML-KEM-768 keys of envelope-v1.json.
func EncapsulationKeys(t testing.TB) [][]byte {
	var v struct {
		Vectors []struct {
			Ek string `json:"ek"`
		} `json:"vectors"`
	}
	load(t, "envelope-v1.json", &v)
	out := make([][]byte, len(v.Vectors))
	for i, x := range v.Vectors {
		out[i] = unhex(t, x.Ek)
	}
	return out
}

// IdentityKey is one key case of identity-v1.json.
type IdentityKey struct {
	Seed, KLIK, KLVK, Fingerprint, AddressHex []byte
	Address                                   string
}

// IdentitySignature is one signature case of identity-v1.json: a deterministic
// ML-DSA-65 signature (all-zero randomness) under a FIPS 204 context.
type IdentitySignature struct {
	Description                                     string
	Seed, Message, Context, Signature, WrongContext []byte
}

// Identity returns the keys and signatures of identity-v1.json (spec/01).
func Identity(t testing.TB) ([]IdentityKey, []IdentitySignature) {
	var v struct {
		Keys []struct {
			Seed        string `json:"seed"`
			KLIK        string `json:"klik"`
			KLVK        string `json:"klvk"`
			Fingerprint string `json:"fingerprint"`
			AddressHex  string `json:"address_hex"`
			Address     string `json:"address"`
		} `json:"keys"`
		Signatures []struct {
			Description  string `json:"description"`
			Seed         string `json:"seed"`
			Message      string `json:"message"`
			Context      string `json:"context"`
			Signature    string `json:"signature"`
			WrongContext string `json:"wrong_context"`
		} `json:"signatures"`
	}
	load(t, "identity-v1.json", &v)
	keys := make([]IdentityKey, len(v.Keys))
	for i, k := range v.Keys {
		keys[i] = IdentityKey{
			Seed: unhex(t, k.Seed), KLIK: unhex(t, k.KLIK), KLVK: unhex(t, k.KLVK),
			Fingerprint: unhex(t, k.Fingerprint), AddressHex: unhex(t, k.AddressHex),
			Address: k.Address,
		}
	}
	sigs := make([]IdentitySignature, len(v.Signatures))
	for i, s := range v.Signatures {
		sigs[i] = IdentitySignature{
			Description: s.Description, Seed: unhex(t, s.Seed), Message: unhex(t, s.Message),
			Context: unhex(t, s.Context), Signature: unhex(t, s.Signature),
			WrongContext: unhex(t, s.WrongContext),
		}
	}
	return keys, sigs
}

// ConversationKeyPackage is one key package case of conversations-v1.json: a
// KLCM frame holding an MLS key package, and whether its credential is bound to
// its signature key.
type ConversationKeyPackage struct {
	Name                         string
	Frame, SignatureKey, Address []byte
	Valid                        bool
}

// ConversationKeyPackages returns the key packages of conversations-v1.json and
// the time they were generated (Unix seconds).
func ConversationKeyPackages(t testing.TB) ([]ConversationKeyPackage, uint64) {
	var v struct {
		GeneratedAt uint64 `json:"generated_at"`
		KeyPackages []struct {
			Name         string `json:"name"`
			Frame        string `json:"frame"`
			SignatureKey string `json:"signature_key"`
			AddressHex   string `json:"address_hex"`
			Valid        bool   `json:"valid"`
		} `json:"key_packages"`
	}
	load(t, "conversations-v1.json", &v)
	out := make([]ConversationKeyPackage, len(v.KeyPackages))
	for i, k := range v.KeyPackages {
		out[i] = ConversationKeyPackage{
			Name:         k.Name,
			Frame:        unhex(t, k.Frame),
			SignatureKey: unhex(t, k.SignatureKey),
			Address:      unhex(t, k.AddressHex),
			Valid:        k.Valid,
		}
	}
	return out, v.GeneratedAt
}
