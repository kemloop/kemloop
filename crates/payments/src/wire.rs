//! The little of the protobuf encoding that the chain's messages need.

/// Writes fields in order; as the chain requires, a field with its default value
/// is left out.
#[derive(Default)]
pub(crate) struct Writer(pub Vec<u8>);

impl Writer {
    fn varint(&mut self, mut v: u64) {
        while v >= 0x80 {
            self.0.push(v as u8 | 0x80);
            v >>= 7;
        }
        self.0.push(v as u8);
    }

    pub fn number(mut self, field: u32, v: u64) -> Self {
        if v != 0 {
            self.varint(u64::from(field) << 3);
            self.varint(v);
        }
        self
    }

    pub fn bytes(self, field: u32, v: impl AsRef<[u8]>) -> Self {
        if v.as_ref().is_empty() {
            self
        } else {
            self.message(field, v)
        }
    }

    /// Like [`Writer::bytes`], also when it is empty: a nested message that is present.
    pub fn message(mut self, field: u32, v: impl AsRef<[u8]>) -> Self {
        let v = v.as_ref();
        self.varint(u64::from(field) << 3 | 2);
        self.varint(v.len() as u64);
        self.0.extend_from_slice(v);
        self
    }
}

/// A field's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Value<'a> {
    Number(u64),
    Bytes(&'a [u8]),
}

/// The fields of an encoded message, or `None` if it is not one.
pub(crate) fn fields(mut b: &[u8]) -> Option<Vec<(u32, Value<'_>)>> {
    fn varint(b: &mut &[u8]) -> Option<u64> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let (&first, rest) = b.split_first()?;
            *b = rest;
            v |= u64::from(first & 0x7f) << shift;
            if first < 0x80 {
                return Some(v);
            }
        }
        None
    }
    let mut out = Vec::new();
    while !b.is_empty() {
        let tag = varint(&mut b)?;
        let field = u32::try_from(tag >> 3).ok()?;
        let size = match tag & 7 {
            0 => {
                out.push((field, Value::Number(varint(&mut b)?)));
                continue;
            }
            1 => 8,
            2 => usize::try_from(varint(&mut b)?).ok()?,
            5 => 4,
            _ => return None,
        };
        if b.len() < size {
            return None;
        }
        let (value, rest) = b.split_at(size);
        b = rest;
        out.push((field, Value::Bytes(value)));
    }
    Some(out)
}

/// The decoded message, for reading fields by number.
pub(crate) struct Message<'a>(Vec<(u32, Value<'a>)>);

impl<'a> Message<'a> {
    pub fn read(b: &'a [u8]) -> Option<Self> {
        fields(b).map(Self)
    }

    pub fn number(&self, field: u32) -> u64 {
        match self.0.iter().rev().find(|(f, _)| *f == field) {
            Some((_, Value::Number(n))) => *n,
            _ => 0,
        }
    }

    pub fn all(&self, field: u32) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.0.iter().filter_map(move |(f, v)| match v {
            Value::Bytes(b) if *f == field => Some(*b),
            _ => None,
        })
    }

    pub fn bytes(&self, field: u32) -> &'a [u8] {
        self.all(field).last().unwrap_or_default()
    }

    pub fn text(&self, field: u32) -> String {
        String::from_utf8_lossy(self.bytes(field)).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_garbage() {
        let w = Writer::default()
            .number(1, 300)
            .number(2, 0)
            .bytes(3, "hi")
            .message(4, []);
        assert_eq!(w.0, [0x08, 0xac, 0x02, 0x1a, 2, b'h', b'i', 0x22, 0]);
        let m = Message::read(&w.0).unwrap();
        assert_eq!((m.number(1), m.number(2)), (300, 0));
        assert_eq!(m.text(3), "hi");
        assert!(m.bytes(4).is_empty());
        for bad in [&[0x08][..], &[0x1a, 5, 1], &[0x0b], &[0xff; 12]] {
            assert!(Message::read(bad).is_none());
        }
    }
}
