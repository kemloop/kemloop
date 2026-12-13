//! Proofs of retention (`spec/05-mailbox-protocol.md` §4).
//!
//! A challenger who knows only the receipt (`fragment_root`, `envelope_len`, `k`, `n`)
//! asks a node for one 1 KiB block of a fragment it should hold. The block is chosen
//! from a fresh random nonce, so the node cannot precompute answers; it must return
//! the block bytes and two Merkle paths (block → fragment digest → `fragment_root`).

use crate::codec::{Reader, Writer};
use crate::fragment::{block_tree, Fragment, FragmentParams};
use crate::merkle::{leaf_hash, Proof, BLOCK_LEN};
use crate::{Digest32, Error};

/// A retention challenge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Challenge {
    /// Which packet.
    pub packet_id: Digest32,
    /// Which fragment the node claims to hold.
    pub fragment_index: u16,
    /// Fresh randomness from the challenger.
    pub nonce: [u8; 32],
}

impl Challenge {
    /// The block the node must return: `BLAKE3(nonce ‖ packet_id ‖ index) mod blocks`.
    pub fn block_index(&self, blocks_per_fragment: usize) -> usize {
        let mut h = blake3::Hasher::new();
        h.update(b"kemloop/retention/v1");
        h.update(&self.nonce);
        h.update(&self.packet_id);
        h.update(&self.fragment_index.to_be_bytes());
        let x = u64::from_be_bytes(h.finalize().as_bytes()[..8].try_into().expect("8 bytes"));
        (x % blocks_per_fragment as u64) as usize
    }

    /// `packet_id(32) ‖ fragment_index u16 ‖ nonce(32)`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.bytes(&self.packet_id)
            .u16(self.fragment_index)
            .bytes(&self.nonce);
        w.0
    }

    /// Parses [`Challenge::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let c = Self {
            packet_id: r.array()?,
            fragment_index: r.u16()?,
            nonce: r.array()?,
        };
        r.finish()?;
        Ok(c)
    }
}

/// A node's answer to a [`Challenge`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetentionProof {
    /// The requested block.
    pub block: Vec<u8>,
    /// Path from the block's leaf to the fragment digest.
    pub block_proof: Proof,
    /// Path from the fragment digest to `fragment_root`.
    pub fragment_proof: Proof,
}

impl RetentionProof {
    /// Answers `challenge` from a stored fragment.
    pub fn answer(challenge: &Challenge, fragment: &Fragment) -> Result<Self, Error> {
        if challenge.packet_id != fragment.packet_id || challenge.fragment_index != fragment.index {
            return Err(Error::Mismatch);
        }
        let tree = block_tree(&fragment.data);
        let i = challenge.block_index(tree.len());
        Ok(Self {
            block: fragment.data[i * BLOCK_LEN..(i + 1) * BLOCK_LEN].to_vec(),
            block_proof: tree.proof(i),
            fragment_proof: fragment.proof.clone(),
        })
    }

    /// Checks the answer using only data from the receipt.
    pub fn verify(
        &self,
        challenge: &Challenge,
        fragment_root: &Digest32,
        params: FragmentParams,
        envelope_len: u64,
    ) -> Result<(), Error> {
        params.validate()?;
        if self.block.len() != BLOCK_LEN
            || usize::from(challenge.fragment_index) >= usize::from(params.n)
        {
            return Err(Error::BadProof);
        }
        let blocks = params.blocks_per_fragment(envelope_len);
        let i = challenge.block_index(blocks);
        // Recompute the fragment digest from the block and its path.
        let digest = self.block_proof.root(leaf_hash(&self.block), i, blocks)?;
        self.fragment_proof.verify(
            digest,
            usize::from(challenge.fragment_index),
            usize::from(params.n),
            fragment_root,
        )
    }

    /// `block_len u32 ‖ block ‖ count u8 ‖ path ‖ count u8 ‖ path`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.var(&self.block);
        for p in [&self.block_proof, &self.fragment_proof] {
            w.u8(p.path.len() as u8);
            for h in &p.path {
                w.bytes(h);
            }
        }
        w.0
    }

    /// Parses [`RetentionProof::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let block = r.var()?.to_vec();
        let read_proof = |r: &mut Reader| -> Result<Proof, Error> {
            let n = r.u8()?;
            Ok(Proof {
                path: (0..n).map(|_| r.array()).collect::<Result<_, _>>()?,
            })
        };
        let block_proof = read_proof(&mut r)?;
        let fragment_proof = read_proof(&mut r)?;
        r.finish()?;
        Ok(Self {
            block,
            block_proof,
            fragment_proof,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fragment::fragment;

    #[test]
    fn honest_node_passes_cheater_fails() {
        let mut env = vec![0u8; 50_000];
        blake3::Hasher::new().finalize_xof().fill(&mut env);
        let p = FragmentParams::default();
        let f = fragment(&env, p).unwrap();
        for nonce in 0..20u8 {
            for frag in &f.fragments {
                let c = Challenge {
                    packet_id: f.packet_id,
                    fragment_index: frag.index,
                    nonce: [nonce; 32],
                };
                let proof = RetentionProof::answer(&c, frag).unwrap();
                let proof = RetentionProof::from_bytes(&proof.to_bytes()).unwrap();
                proof
                    .verify(&c, &f.fragment_root, p, env.len() as u64)
                    .unwrap();
                let mut bad = proof.clone();
                bad.block[0] ^= 1;
                assert!(bad
                    .verify(&c, &f.fragment_root, p, env.len() as u64)
                    .is_err());
                // Answering for another fragment index fails.
                let other = Challenge {
                    fragment_index: (frag.index + 1) % 16,
                    ..c.clone()
                };
                assert!(proof
                    .verify(&other, &f.fragment_root, p, env.len() as u64)
                    .is_err());
            }
        }
    }
}
