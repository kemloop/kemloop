//! Reputation computed on the device: vouches, gravity (personalized PageRank with petgraph), weighted blocks, decay, level and 1-100 score. Evidence never leaves the device; only the signed level is published.

#![forbid(unsafe_code)]
