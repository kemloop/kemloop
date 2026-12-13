package types_test

import (
	"crypto/sha3"
	"testing"

	"github.com/kemloop/kemloop/chain/x/attestations/types"
)

func leaves(n int) [][32]byte {
	out := make([][32]byte, n)
	for i := range out {
		out[i] = sha3.Sum256([]byte{byte(i), byte(i >> 8)})
	}
	return out
}

func TestMerklePaths(t *testing.T) {
	for n := 1; n <= 33; n++ {
		ls := leaves(n)
		root := types.MerkleRoot(ls)
		for i := range ls {
			path := types.MerklePath(ls, i)
			if !types.VerifyMerklePath(root, ls[i], uint32(i), uint32(n), path) {
				t.Fatalf("n=%d i=%d: valid path rejected", n, i)
			}
			if types.VerifyMerklePath(root, ls[(i+1)%n], uint32(i), uint32(n), path) && n > 1 {
				t.Fatalf("n=%d i=%d: wrong leaf accepted", n, i)
			}
			if len(path) > 0 {
				bad := append([][32]byte(nil), path...)
				bad[0][0] ^= 1
				if types.VerifyMerklePath(root, ls[i], uint32(i), uint32(n), bad) {
					t.Fatalf("n=%d i=%d: tampered path accepted", n, i)
				}
				if types.VerifyMerklePath(root, ls[i], uint32(i), uint32(n), path[:len(path)-1]) {
					t.Fatalf("n=%d i=%d: short path accepted", n, i)
				}
			}
			if types.VerifyMerklePath(root, ls[i], uint32(i), uint32(n), append(path, root)) {
				t.Fatalf("n=%d i=%d: long path accepted", n, i)
			}
		}
		if types.VerifyMerklePath(root, ls[0], uint32(n), uint32(n), nil) {
			t.Fatalf("n=%d: index out of range accepted", n)
		}
	}
}

func TestMerkleShape(t *testing.T) {
	ls := leaves(3)
	want := types.NodeHash(types.NodeHash(ls[0], ls[1]), ls[2])
	if types.MerkleRoot(ls) != want {
		t.Fatal("odd node must be promoted unchanged")
	}
	if types.MerkleRoot(ls[:1]) != ls[0] {
		t.Fatal("root of one leaf is the leaf")
	}
}
