package types

import "crypto/sha3"

// Batch trees (spec/04-attestations.md, section 2) are SHA3-256 trees:
//
//	leaf = SHA3-256(attestation)         (the attestation digest)
//	node = SHA3-256(0x01 ‖ left ‖ right)
//
// A node without a sibling at the end of a level moves up unchanged, as in
// the BLAKE3 trees of crates/packet. Leaves need no separate prefix: a leaf
// is the digest of a KLAT encoding, which never starts with 0x01.

// NodeHash combines two children.
func NodeHash(left, right [32]byte) [32]byte {
	var buf [65]byte
	buf[0] = 0x01
	copy(buf[1:33], left[:])
	copy(buf[33:], right[:])
	return sha3.Sum256(buf[:])
}

// MerkleRoot computes the root over the leaves (zero value if there are none).
func MerkleRoot(leaves [][32]byte) [32]byte {
	if len(leaves) == 0 {
		return [32]byte{}
	}
	level := append([][32]byte(nil), leaves...)
	for len(level) > 1 {
		next := make([][32]byte, 0, (len(level)+1)/2)
		for i := 0; i < len(level); i += 2 {
			if i+1 == len(level) {
				next = append(next, level[i])
			} else {
				next = append(next, NodeHash(level[i], level[i+1]))
			}
		}
		level = next
	}
	return level[0]
}

// MerklePath returns the siblings from leaf `index` up to the root.
func MerklePath(leaves [][32]byte, index int) [][32]byte {
	var path [][32]byte
	level := append([][32]byte(nil), leaves...)
	for len(level) > 1 {
		if sib := index ^ 1; sib < len(level) {
			path = append(path, level[sib])
		}
		next := make([][32]byte, 0, (len(level)+1)/2)
		for i := 0; i < len(level); i += 2 {
			if i+1 == len(level) {
				next = append(next, level[i])
			} else {
				next = append(next, NodeHash(level[i], level[i+1]))
			}
		}
		level, index = next, index/2
	}
	return path
}

// VerifyMerklePath checks that `leaf` at `index` of a tree with `count`
// leaves leads to `root` through `path`.
func VerifyMerklePath(root, leaf [32]byte, index, count uint32, path [][32]byte) bool {
	if count == 0 || index >= count {
		return false
	}
	h, i, n, used := leaf, index, count, 0
	for n > 1 {
		if i == n-1 && n%2 == 1 {
			// promoted without a sibling
		} else {
			if used == len(path) {
				return false
			}
			if i%2 == 0 {
				h = NodeHash(h, path[used])
			} else {
				h = NodeHash(path[used], h)
			}
			used++
		}
		i, n = i/2, (n+1)/2
	}
	return used == len(path) && h == root
}
