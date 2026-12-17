//! Arithmetic in GF(2^8) with the AES polynomial x^8 + x^4 + x^3 + x + 1
//! (`0x11b`), written without branches or table lookups on the operands, so
//! its timing does not depend on secret bytes.

/// Multiplies two field elements (carry-less multiply, reduced by `0x11b`).
pub(crate) fn mul(a: u8, b: u8) -> u8 {
    let (mut a, mut b, mut r) = (a, b, 0u8);
    for _ in 0..8 {
        // Add `a` when the low bit of `b` is set.
        r ^= a & (b & 1).wrapping_neg();
        // Multiply `a` by x, reducing when its high bit was set.
        let carry = (a >> 7).wrapping_neg();
        a = (a << 1) ^ (0x1b & carry);
        b >>= 1;
    }
    r
}

/// The multiplicative inverse, `a^254` (0 maps to 0).
pub(crate) fn inv(a: u8) -> u8 {
    // 254 = 0b11111110: square and multiply with a fixed sequence of steps.
    let a2 = mul(a, a);
    let mut r = a2;
    let mut p = a2;
    for _ in 0..6 {
        p = mul(p, p);
        r = mul(r, p);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_products() {
        // FIPS 197 §4.2: {57} · {83} = {c1}; {57} · {13} = {fe}.
        assert_eq!(mul(0x57, 0x83), 0xc1);
        assert_eq!(mul(0x57, 0x13), 0xfe);
        // FIPS 197 §4.2.1 / §5.1.1: inverse of {53} is {ca}.
        assert_eq!(inv(0x53), 0xca);
    }

    #[test]
    fn every_inverse() {
        assert_eq!(inv(0), 0);
        for a in 1..=255u8 {
            assert_eq!(mul(a, inv(a)), 1, "a = {a:#04x}");
        }
    }

    #[test]
    fn field_laws() {
        for a in 0..=255u8 {
            for b in [0u8, 1, 2, 0x53, 0x80, 0xff] {
                assert_eq!(mul(a, b), mul(b, a));
                assert_eq!(mul(a, b ^ 0x1d), mul(a, b) ^ mul(a, 0x1d));
            }
        }
    }
}
