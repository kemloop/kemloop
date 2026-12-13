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
