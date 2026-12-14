package types_test

import (
	"bytes"
	"crypto/sha3"
	"encoding/binary"
	"encoding/hex"
	"encoding/json"
	"os"
	"path/filepath"
	"reflect"
	"testing"

	"github.com/kemloop/kemloop/chain/internal/vectors"
	"github.com/kemloop/kemloop/chain/x/attestations/types"
)

// batchFile is the layout of spec/test-vectors/kemloop/attestation-batch-v1.json.
type batchFile struct {
	Description string      `json:"description"`
	Generator   string      `json:"generator"`
	LeafRule    string      `json:"leaf_rule"`
	Batches     []batchCase `json:"batches"`
}

type batchCase struct {
	Count  int        `json:"count"`
	Leaves []string   `json:"leaves"`
	Root   string     `json:"root"`
	Paths  [][]string `json:"paths"`
}

// batchLeaves are the test leaves: the first is the digest of the attestation
// in packet-v1.json, the others SHA3-256("kemloop batch vector" || i u32).
func batchLeaves(t *testing.T, n int) [][32]byte {
	out := make([][32]byte, n)
	out[0] = sha3.Sum256(vectors.Attestation(t))
	for i := 1; i < n; i++ {
		out[i] = sha3.Sum256(binary.BigEndian.AppendUint32([]byte("kemloop batch vector"), uint32(i)))
	}
	return out
}

func generateBatches(t *testing.T) batchFile {
	f := batchFile{
		Description: "Kemloop attestation batches v1 (spec/04-attestations.md §2): SHA3-256 Merkle trees over attestation digests, node = SHA3-256(0x01 || left || right), a node without sibling moves up unchanged. For each batch: the leaves, the root, and the path of every leaf (siblings from the leaf up).",
		Generator:   "chain/x/attestations/types/batch_vectors_test.go",
		LeafRule:    "leaf 0 = SHA3-256 of the attestation in packet-v1.json; leaf i > 0 = SHA3-256(\"kemloop batch vector\" || i as u32 big-endian)",
	}
	for _, n := range []int{1, 2, 3, 5, 8} {
		ls := batchLeaves(t, n)
		root := types.MerkleRoot(ls)
		c := batchCase{Count: n, Root: hex.EncodeToString(root[:])}
		for i, l := range ls {
			c.Leaves = append(c.Leaves, hex.EncodeToString(l[:]))
			path := []string{}
			for _, h := range types.MerklePath(ls, i) {
				path = append(path, hex.EncodeToString(h[:]))
			}
			c.Paths = append(c.Paths, path)
		}
		f.Batches = append(f.Batches, c)
	}
	return f
}

// TestBatchVectors keeps attestation-batch-v1.json in step with the chain code.
// Regenerate with KEMLOOP_REGEN_VECTORS=1 go test ./x/attestations/types -run TestBatchVectors.
func TestBatchVectors(t *testing.T) {
	path := filepath.Join(vectors.Dir(), "attestation-batch-v1.json")
	want := generateBatches(t)
	if os.Getenv("KEMLOOP_REGEN_VECTORS") != "" {
		var buf bytes.Buffer
		enc := json.NewEncoder(&buf)
		enc.SetEscapeHTML(false)
		enc.SetIndent("", "  ")
		if err := enc.Encode(want); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, buf.Bytes(), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	b, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	var got batchFile
	if err := json.Unmarshal(b, &got); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(got, want) {
		t.Fatal("attestation-batch-v1.json does not match the code")
	}
	for _, c := range got.Batches {
		ls := batchLeaves(t, c.Count)
		var root [32]byte
		hex.Decode(root[:], []byte(c.Root))
		for i, p := range c.Paths {
			path := make([][32]byte, len(p))
			for j, h := range p {
				hex.Decode(path[j][:], []byte(h))
			}
			if !types.VerifyMerklePath(root, ls[i], uint32(i), uint32(c.Count), path) {
				t.Errorf("count %d, leaf %d: path does not verify", c.Count, i)
			}
		}
	}
}
