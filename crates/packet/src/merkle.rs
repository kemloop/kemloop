//! BLAKE3 Merkle trees over fixed-size blocks (ADR 0005).
//!
//! * leaf  = BLAKE3(0x00 ‖ block)
//! * node  = BLAKE3(0x01 ‖ left ‖ right)
//! * a level with an odd number of nodes carries its last node up unchanged.
//!
//! The 0x00/0x01 prefixes keep leaves and inner nodes from being confused
//! (second-preimage protection, as in RFC 6962).

use crate::{Digest32, Error};

/// Size of a Merkle block: the unit that retention challenges ask for.
pub const BLOCK_LEN: usize = 1024;

/// Hash of a leaf block.
pub fn leaf_hash(block: &[u8]) -> Digest32 {
    let mut h = blake3::Hasher::new();
    h.update(&[0x00]);
    h.update(block);
    *h.finalize().as_bytes()
}

fn node_hash(l: &Digest32, r: &Digest32) -> Digest32 {
    let mut h = blake3::Hasher::new();
    h.update(&[0x01]);
    h.update(l);
    h.update(r);
    *h.finalize().as_bytes()
}

/// A complete tree, kept by whoever builds the packet (the sender) or a node
/// that wants to answer challenges quickly.
#[derive(Clone, Debug)]
pub struct Tree {
    levels: Vec<Vec<Digest32>>,
}

impl Tree {
    /// Builds the tree from leaf hashes. Panics if `leaves` is empty.
    pub fn from_leaves(leaves: Vec<Digest32>) -> Self {
        assert!(!leaves.is_empty(), "a Merkle tree needs at least one leaf");
        let mut levels = vec![leaves];
        while levels.last().expect("non-empty").len() > 1 {
            let prev = levels.last().expect("non-empty");
            let next = prev
                .chunks(2)
                .map(|p| {
                    if p.len() == 2 {
                        node_hash(&p[0], &p[1])
                    } else {
                        p[0]
                    }
                })
                .collect();
            levels.push(next);
        }
        Self { levels }
    }

    /// The root.
    pub fn root(&self) -> Digest32 {
        self.levels.last().expect("non-empty")[0]
    }

    /// Number of leaves.
    pub fn len(&self) -> usize {
        self.levels[0].len()
    }

    /// Always false: a tree has at least one leaf.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The authentication path for leaf `index`.
    pub fn proof(&self, index: usize) -> Proof {
        let mut path = Vec::new();
        let mut i = index;
        for level in &self.levels[..self.levels.len() - 1] {
            let sibling = i ^ 1;
            if sibling < level.len() {
                path.push(level[sibling]);
            }
            i /= 2;
        }
        Proof { path }
    }
}

/// A Merkle authentication path (sibling hashes from the leaf level upwards).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    /// Sibling hashes, bottom-up. Levels where the node had no sibling are skipped.
    pub path: Vec<Digest32>,
}

impl Proof {
    /// The root obtained by folding `leaf` (leaf number `index` of `leaf_count`) up the path.
    pub fn root(&self, leaf: Digest32, index: usize, leaf_count: usize) -> Result<Digest32, Error> {
        if index >= leaf_count {
            return Err(Error::BadProof);
        }
        let mut acc = leaf;
        let (mut i, mut width) = (index, leaf_count);
        let mut path = self.path.iter();
        while width > 1 {
            if (i ^ 1) < width {
                let s = path.next().ok_or(Error::BadProof)?;
                acc = if i % 2 == 0 {
                    node_hash(&acc, s)
                } else {
                    node_hash(s, &acc)
                };
            }
            i /= 2;
            width = width.div_ceil(2);
        }
        if path.next().is_some() {
            return Err(Error::BadProof);
        }
        Ok(acc)
    }

    /// Checks that `leaf` is leaf number `index` of a tree with `leaf_count` leaves and root `root`.
    pub fn verify(
        &self,
        leaf: Digest32,
        index: usize,
        leaf_count: usize,
        root: &Digest32,
    ) -> Result<(), Error> {
        if &self.root(leaf, index, leaf_count)? != root {
            return Err(Error::BadProof);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_leaf_proves_for_many_sizes() {
        for n in 1..40usize {
            let leaves: Vec<_> = (0..n).map(|i| leaf_hash(&[i as u8])).collect();
            let t = Tree::from_leaves(leaves.clone());
            for (i, l) in leaves.iter().enumerate() {
                t.proof(i).verify(*l, i, n, &t.root()).unwrap();
                assert!(t.proof(i).verify(leaf_hash(b"x"), i, n, &t.root()).is_err());
                if n > 1 {
                    assert!(t.proof(i).verify(*l, (i + 1) % n, n, &t.root()).is_err());
                }
            }
        }
    }
}
