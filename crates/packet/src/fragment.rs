//! Reed-Solomon fragmentation of an envelope (`spec/03-packets-and-receipts.md` §2).
//!
//! The envelope is cut into `k` equal shards (zero-padded) and `n − k` recovery
//! shards are added with a systematic Reed-Solomon code over GF(2^16)
//! (`reed-solomon-simd`, the Leopard algorithm). Any `k` of the `n` fragments rebuild it.
//!
//! Every shard is a whole number of [`BLOCK_LEN`]-byte blocks. Each fragment has a
//! BLAKE3 Merkle root over its blocks (`fragment_digest`), and `fragment_root` is
//! the Merkle root over the `n` fragment digests. So a node holding fragment `i`
//! can show it belongs to the packet (one short proof), and can answer retention
//! challenges about any single block (chapter 05).

use crate::codec::{prefix, Reader, Writer};
use crate::merkle::{leaf_hash, Proof, Tree, BLOCK_LEN};
use crate::{packet_id, Digest32, Error};

/// Magic of an encoded fragment.
pub const FRAGMENT_MAGIC: [u8; 4] = *b"KLFR";
/// Format version of fragments.
pub const FRAGMENT_VERSION: u8 = 1;
/// Suite: Reed-Solomon GF(2^16) (Leopard) + BLAKE3 Merkle tree over 1 KiB blocks.
pub const SUITE_RS_BLAKE3: u16 = 0x0301;
/// Largest envelope accepted by single-shot fragmentation (64 MiB).
pub const MAX_ENVELOPE_LEN: u64 = 64 * 1024 * 1024;

/// Erasure-code parameters: any `k` of `n` fragments rebuild the packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FragmentParams {
    /// Fragments needed to rebuild.
    pub k: u8,
    /// Fragments produced.
    pub n: u8,
}

impl Default for FragmentParams {
    /// `k = 10, n = 16`: up to six fragments may be lost.
    fn default() -> Self {
        Self { k: 10, n: 16 }
    }
}

impl FragmentParams {
    /// Checks `1 ≤ k < n`.
    pub fn validate(self) -> Result<(), Error> {
        if self.k == 0 || self.k >= self.n {
            return Err(Error::BadParams);
        }
        Ok(())
    }

    /// Length of every fragment's data for an envelope of `envelope_len` bytes:
    /// `ceil(envelope_len / k)` rounded up to a whole number of blocks.
    pub fn shard_len(self, envelope_len: u64) -> usize {
        let per = envelope_len.div_ceil(u64::from(self.k)).max(1) as usize;
        per.div_ceil(BLOCK_LEN) * BLOCK_LEN
    }

    /// Number of Merkle blocks in each fragment.
    pub fn blocks_per_fragment(self, envelope_len: u64) -> usize {
        self.shard_len(envelope_len) / BLOCK_LEN
    }
}

/// Merkle root over the blocks of one fragment's data.
pub fn fragment_digest(data: &[u8]) -> Digest32 {
    block_tree(data).root()
}

pub(crate) fn block_tree(data: &[u8]) -> Tree {
    Tree::from_leaves(data.chunks(BLOCK_LEN).map(leaf_hash).collect())
}

/// One fragment as stored by a mailbox node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment {
    /// `SHA3-256(envelope)`.
    pub packet_id: Digest32,
    /// Position: `0..k` are original shards, `k..n` recovery shards.
    pub index: u16,
    /// Code parameters.
    pub params: FragmentParams,
    /// Length of the envelope before padding.
    pub envelope_len: u64,
    /// Merkle path from this fragment's digest to `fragment_root`.
    pub proof: Proof,
    /// Shard bytes (`params.shard_len(envelope_len)` long).
    pub data: Vec<u8>,
}

impl Fragment {
    /// Checks the fragment against the `fragment_root` from the sender's receipt.
    pub fn verify(&self, fragment_root: &Digest32) -> Result<(), Error> {
        self.params.validate()?;
        if usize::from(self.index) >= usize::from(self.params.n)
            || self.data.len() != self.params.shard_len(self.envelope_len)
        {
            return Err(Error::Mismatch);
        }
        self.proof
            .verify(
                fragment_digest(&self.data),
                usize::from(self.index),
                usize::from(self.params.n),
                fragment_root,
            )
            .map_err(|_| Error::Mismatch)
    }

    /// Fixed binary encoding:
    /// `"KLFR" ‖ 0x01 ‖ 0x0301 ‖ packet_id(32) ‖ index u16 ‖ k u8 ‖ n u8 ‖
    /// envelope_len u64 ‖ proof_len u8 ‖ proof(32 × proof_len) ‖ data_len u32 ‖ data`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        prefix(&mut w, FRAGMENT_MAGIC, FRAGMENT_VERSION, SUITE_RS_BLAKE3);
        w.bytes(&self.packet_id)
            .u16(self.index)
            .u8(self.params.k)
            .u8(self.params.n)
            .u64(self.envelope_len)
            .u8(self.proof.path.len() as u8);
        for h in &self.proof.path {
            w.bytes(h);
        }
        w.var(&self.data);
        w.0
    }

    /// Parses [`Fragment::to_bytes`]. Does not check the fragment against a root.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(FRAGMENT_MAGIC, FRAGMENT_VERSION, SUITE_RS_BLAKE3)?;
        let packet_id = r.array()?;
        let index = r.u16()?;
        let params = FragmentParams {
            k: r.u8()?,
            n: r.u8()?,
        };
        let envelope_len = r.u64()?;
        let count = r.u8()?;
        let path = (0..count).map(|_| r.array()).collect::<Result<_, _>>()?;
        let data = r.var()?.to_vec();
        r.finish()?;
        params.validate()?;
        if envelope_len == 0 || envelope_len > MAX_ENVELOPE_LEN {
            return Err(Error::Malformed);
        }
        Ok(Self {
            packet_id,
            index,
            params,
            envelope_len,
            proof: Proof { path },
            data,
        })
    }
}

/// The result of fragmenting one envelope.
#[derive(Clone, Debug)]
pub struct Fragmented {
    /// `SHA3-256(envelope)`.
    pub packet_id: Digest32,
    /// Merkle root over the fragment digests; goes into the receipt.
    pub fragment_root: Digest32,
    /// The `n` fragments, in index order.
    pub fragments: Vec<Fragment>,
}

/// Splits `envelope` into `params.n` fragments.
pub fn fragment(envelope: &[u8], params: FragmentParams) -> Result<Fragmented, Error> {
    params.validate()?;
    let len = envelope.len() as u64;
    if len == 0 || len > MAX_ENVELOPE_LEN {
        return Err(Error::Malformed);
    }
    let shard_len = params.shard_len(len);
    let (k, n) = (usize::from(params.k), usize::from(params.n));
    let mut padded = envelope.to_vec();
    padded.resize(shard_len * k, 0);
    let originals: Vec<&[u8]> = padded.chunks(shard_len).collect();
    let recovery = reed_solomon_simd::encode(k, n - k, &originals).map_err(|_| Error::Codec)?;
    let shards: Vec<Vec<u8>> = originals
        .iter()
        .map(|s| s.to_vec())
        .chain(recovery)
        .collect();

    let outer = Tree::from_leaves(shards.iter().map(|s| fragment_digest(s)).collect());
    let pid = packet_id(envelope);
    let fragments = shards
        .into_iter()
        .enumerate()
        .map(|(i, data)| Fragment {
            packet_id: pid,
            index: i as u16,
            params,
            envelope_len: len,
            proof: outer.proof(i),
            data,
        })
        .collect();
    Ok(Fragmented {
        packet_id: pid,
        fragment_root: outer.root(),
        fragments,
    })
}

/// Rebuilds the envelope from any `k` fragments that verify against `fragment_root`,
/// and checks the result against `packet_id`. Fragments that do not verify are ignored.
pub fn reassemble(
    fragments: &[Fragment],
    packet_id_expected: &Digest32,
    fragment_root: &Digest32,
) -> Result<Vec<u8>, Error> {
    let good: Vec<&Fragment> = fragments
        .iter()
        .filter(|f| &f.packet_id == packet_id_expected && f.verify(fragment_root).is_ok())
        .collect();
    let first = good.first().ok_or(Error::NotEnoughFragments)?;
    let (params, len) = (first.params, first.envelope_len);
    let shard_len = params.shard_len(len);
    let good: Vec<&Fragment> = good
        .into_iter()
        .filter(|f| f.params == params && f.envelope_len == len)
        .collect();
    let (k, n) = (usize::from(params.k), usize::from(params.n));

    let mut originals: Vec<Option<&[u8]>> = vec![None; k];
    let mut recovery: Vec<(usize, &[u8])> = Vec::new();
    for f in &good {
        let i = usize::from(f.index);
        if i < k {
            originals[i] = Some(&f.data);
        } else if !recovery.iter().any(|(j, _)| *j == i - k) {
            recovery.push((i - k, &f.data));
        }
    }
    let have = originals.iter().flatten().count();
    if have + recovery.len() < k {
        return Err(Error::NotEnoughFragments);
    }
    let restored = if have == k {
        Default::default()
    } else {
        reed_solomon_simd::decode(
            k,
            n - k,
            originals
                .iter()
                .enumerate()
                .filter_map(|(i, s)| s.map(|s| (i, s))),
            recovery.iter().copied(),
        )
        .map_err(|_| Error::Codec)?
    };
    let mut out = Vec::with_capacity(shard_len * k);
    for (i, s) in originals.iter().enumerate() {
        match s {
            Some(s) => out.extend_from_slice(s),
            None => out.extend_from_slice(restored.get(&i).ok_or(Error::Codec)?),
        }
    }
    out.truncate(len as usize);
    if &packet_id(&out) != packet_id_expected {
        return Err(Error::Mismatch);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(len: usize) -> Vec<u8> {
        let mut v = vec![0u8; len];
        blake3::Hasher::new().finalize_xof().fill(&mut v);
        v
    }

    #[test]
    fn rebuilds_from_any_k() {
        let env = sample(25_000);
        let p = FragmentParams::default();
        let f = fragment(&env, p).unwrap();
        assert_eq!(f.fragments.len(), 16);
        for frag in &f.fragments {
            frag.verify(&f.fragment_root).unwrap();
            assert_eq!(Fragment::from_bytes(&frag.to_bytes()).unwrap(), *frag);
        }
        // Lose six fragments in different patterns.
        for drop in [
            [0, 1, 2, 3, 4, 5],
            [10, 11, 12, 13, 14, 15],
            [0, 3, 7, 9, 12, 15],
        ] {
            let rest: Vec<_> = f
                .fragments
                .iter()
                .filter(|x| !drop.contains(&usize::from(x.index)))
                .cloned()
                .collect();
            assert_eq!(
                reassemble(&rest, &f.packet_id, &f.fragment_root).unwrap(),
                env
            );
        }
        let too_few: Vec<_> = f.fragments[..9].to_vec();
        assert_eq!(
            reassemble(&too_few, &f.packet_id, &f.fragment_root),
            Err(Error::NotEnoughFragments)
        );
    }

    #[test]
    fn tampered_fragments_are_ignored() {
        let env = sample(5_000);
        let f = fragment(&env, FragmentParams { k: 2, n: 4 }).unwrap();
        let mut frags = f.fragments.clone();
        frags[0].data[0] ^= 1;
        assert_eq!(frags[0].verify(&f.fragment_root), Err(Error::Mismatch));
        assert_eq!(
            reassemble(&frags, &f.packet_id, &f.fragment_root).unwrap(),
            env
        );
        frags[1].data[0] ^= 1;
        frags[2].data[0] ^= 1;
        assert_eq!(
            reassemble(&frags, &f.packet_id, &f.fragment_root),
            Err(Error::NotEnoughFragments)
        );
    }

    #[test]
    fn small_and_odd_sizes() {
        for len in [1usize, 2, 1023, 1024, 1025, 10_240, 10_241] {
            let env = sample(len);
            let f = fragment(&env, FragmentParams { k: 3, n: 5 }).unwrap();
            let rest = &f.fragments[2..];
            assert_eq!(
                reassemble(rest, &f.packet_id, &f.fragment_root).unwrap(),
                env
            );
        }
        assert_eq!(
            fragment(&[], FragmentParams::default()).unwrap_err(),
            Error::Malformed
        );
        assert_eq!(
            fragment(b"x", FragmentParams { k: 4, n: 4 }).unwrap_err(),
            Error::BadParams
        );
    }
}
