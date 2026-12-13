//! Wire messages of the mailbox protocol `/kemloop/mailbox/1` (`spec/05-mailbox-protocol.md` §5).
//!
//! Every message is one frame: `length u32 ‖ body`, big-endian, at most
//! [`MAX_FRAME_LEN`] bytes. The body starts with a one-byte tag.

use std::io;

use futures::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use libp2p::StreamProtocol;
use packet::Digest32;

/// Protocol id negotiated by libp2p.
pub const PROTOCOL: StreamProtocol = StreamProtocol::new("/kemloop/mailbox/1");
/// Largest frame accepted (9 MiB): one fragment of at most 8 MiB plus its receipt.
pub const MAX_FRAME_LEN: usize = 9 * 1024 * 1024;

/// A request to a mailbox node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// Store one fragment, together with the sender's signed receipt.
    Store {
        /// Encoded `KLRC` receipt.
        receipt: Vec<u8>,
        /// Encoded `KLFR` fragment.
        fragment: Vec<u8>,
    },
    /// Return fragment `index` of a packet.
    Fetch {
        /// Packet id.
        packet_id: Digest32,
        /// Fragment index.
        index: u16,
    },
    /// Return the indices of the fragments of a packet held by this node.
    List {
        /// Packet id.
        packet_id: Digest32,
    },
    /// Answer a retention challenge (`spec/05` §4).
    Challenge {
        /// Encoded challenge.
        challenge: Vec<u8>,
    },
    /// The recipient collected the packet: delete it.
    Collected {
        /// Encoded `KLAT` attestation of kind `collected`.
        attestation: Vec<u8>,
    },
}

/// Error codes carried in [`Response::Error`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ErrorCode {
    /// The request could not be parsed.
    Malformed = 1,
    /// A signature, proof or digest did not check.
    Invalid = 2,
    /// The node does not hold what was asked for.
    NotFound = 3,
    /// The receipt has expired, or the packet was already collected.
    Gone = 4,
    /// Over a size or time limit.
    Limit = 5,
    /// Node-side failure (storage).
    Internal = 6,
}

impl ErrorCode {
    fn from_u8(v: u8) -> io::Result<Self> {
        Ok(match v {
            1 => Self::Malformed,
            2 => Self::Invalid,
            3 => Self::NotFound,
            4 => Self::Gone,
            5 => Self::Limit,
            6 => Self::Internal,
            _ => return Err(bad("unknown error code")),
        })
    }
}

/// A mailbox node's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    /// Done.
    Ok,
    /// An encoded `KLFR` fragment.
    Fragment(Vec<u8>),
    /// Fragment indices held for a packet.
    Indices(Vec<u16>),
    /// An encoded retention proof.
    Proof(Vec<u8>),
    /// The request failed.
    Error {
        /// Machine-readable reason.
        code: ErrorCode,
        /// Human-readable detail.
        message: String,
    },
}

impl Response {
    /// Shorthand for an error response.
    pub fn error(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Error {
            code,
            message: message.into(),
        }
    }
}

fn bad(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

fn put_var(out: &mut Vec<u8>, b: &[u8]) {
    out.extend_from_slice(&(b.len() as u32).to_be_bytes());
    out.extend_from_slice(b);
}

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        if self.0.len() < n {
            return Err(bad("truncated message"));
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn u8(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> io::Result<u16> {
        Ok(u16::from_be_bytes(
            self.take(2)?.try_into().expect("2 bytes"),
        ))
    }
    fn digest(&mut self) -> io::Result<Digest32> {
        Ok(self.take(32)?.try_into().expect("32 bytes"))
    }
    fn var(&mut self) -> io::Result<Vec<u8>> {
        let n = u32::from_be_bytes(self.take(4)?.try_into().expect("4 bytes")) as usize;
        Ok(self.take(n)?.to_vec())
    }
    fn end(self) -> io::Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(bad("trailing bytes"))
        }
    }
}

impl Request {
    /// Message body (without the frame length).
    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::new();
        match self {
            Self::Store { receipt, fragment } => {
                o.push(0x01);
                put_var(&mut o, receipt);
                put_var(&mut o, fragment);
            }
            Self::Fetch { packet_id, index } => {
                o.push(0x02);
                o.extend_from_slice(packet_id);
                o.extend_from_slice(&index.to_be_bytes());
            }
            Self::List { packet_id } => {
                o.push(0x03);
                o.extend_from_slice(packet_id);
            }
            Self::Challenge { challenge } => {
                o.push(0x04);
                put_var(&mut o, challenge);
            }
            Self::Collected { attestation } => {
                o.push(0x05);
                put_var(&mut o, attestation);
            }
        }
        o
    }

    /// Parses [`Request::encode`].
    pub fn decode(b: &[u8]) -> io::Result<Self> {
        let mut c = Cursor(b);
        let r = match c.u8()? {
            0x01 => Self::Store {
                receipt: c.var()?,
                fragment: c.var()?,
            },
            0x02 => Self::Fetch {
                packet_id: c.digest()?,
                index: c.u16()?,
            },
            0x03 => Self::List {
                packet_id: c.digest()?,
            },
            0x04 => Self::Challenge {
                challenge: c.var()?,
            },
            0x05 => Self::Collected {
                attestation: c.var()?,
            },
            _ => return Err(bad("unknown request")),
        };
        c.end()?;
        Ok(r)
    }
}

impl Response {
    /// Message body (without the frame length).
    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::new();
        match self {
            Self::Ok => o.push(0x80),
            Self::Fragment(f) => {
                o.push(0x81);
                put_var(&mut o, f);
            }
            Self::Indices(v) => {
                o.push(0x82);
                o.extend_from_slice(&(v.len() as u16).to_be_bytes());
                for i in v {
                    o.extend_from_slice(&i.to_be_bytes());
                }
            }
            Self::Proof(p) => {
                o.push(0x83);
                put_var(&mut o, p);
            }
            Self::Error { code, message } => {
                o.push(0xff);
                o.push(*code as u8);
                put_var(&mut o, message.as_bytes());
            }
        }
        o
    }

    /// Parses [`Response::encode`].
    pub fn decode(b: &[u8]) -> io::Result<Self> {
        let mut c = Cursor(b);
        let r = match c.u8()? {
            0x80 => Self::Ok,
            0x81 => Self::Fragment(c.var()?),
            0x82 => {
                let n = c.u16()?;
                Self::Indices((0..n).map(|_| c.u16()).collect::<io::Result<_>>()?)
            }
            0x83 => Self::Proof(c.var()?),
            0xff => Self::Error {
                code: ErrorCode::from_u8(c.u8()?)?,
                message: String::from_utf8(c.var()?).map_err(|_| bad("bad utf-8"))?,
            },
            _ => return Err(bad("unknown response")),
        };
        c.end()?;
        Ok(r)
    }
}

async fn read_frame<T: AsyncRead + Unpin + Send>(io: &mut T) -> io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    io.read_exact(&mut len).await?;
    let len = u32::from_be_bytes(len) as usize;
    if len > MAX_FRAME_LEN {
        return Err(bad("frame too large"));
    }
    let mut buf = vec![0u8; len];
    io.read_exact(&mut buf).await?;
    Ok(buf)
}

async fn write_frame<T: AsyncWrite + Unpin + Send>(io: &mut T, body: &[u8]) -> io::Result<()> {
    if body.len() > MAX_FRAME_LEN {
        return Err(bad("frame too large"));
    }
    io.write_all(&(body.len() as u32).to_be_bytes()).await?;
    io.write_all(body).await?;
    io.close().await
}

/// libp2p request-response codec for the mailbox protocol.
#[derive(Clone, Copy, Debug, Default)]
pub struct Codec;

impl libp2p::request_response::Codec for Codec {
    type Protocol = StreamProtocol;
    type Request = Request;
    type Response = Response;

    async fn read_request<T>(&mut self, _: &StreamProtocol, io: &mut T) -> io::Result<Request>
    where
        T: AsyncRead + Unpin + Send,
    {
        Request::decode(&read_frame(io).await?)
    }

    async fn read_response<T>(&mut self, _: &StreamProtocol, io: &mut T) -> io::Result<Response>
    where
        T: AsyncRead + Unpin + Send,
    {
        Response::decode(&read_frame(io).await?)
    }

    async fn write_request<T>(
        &mut self,
        _: &StreamProtocol,
        io: &mut T,
        r: Request,
    ) -> io::Result<()>
    where
        T: AsyncWrite + Unpin + Send,
    {
        write_frame(io, &r.encode()).await
    }

    async fn write_response<T>(
        &mut self,
        _: &StreamProtocol,
        io: &mut T,
        r: Response,
    ) -> io::Result<()>
    where
        T: AsyncWrite + Unpin + Send,
    {
        write_frame(io, &r.encode()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let reqs = [
            Request::Store {
                receipt: vec![1, 2],
                fragment: vec![3],
            },
            Request::Fetch {
                packet_id: [7; 32],
                index: 9,
            },
            Request::List { packet_id: [8; 32] },
            Request::Challenge {
                challenge: vec![0; 66],
            },
            Request::Collected {
                attestation: vec![5; 10],
            },
        ];
        for r in reqs {
            assert_eq!(Request::decode(&r.encode()).unwrap(), r);
        }
        let resps = [
            Response::Ok,
            Response::Fragment(vec![1; 5]),
            Response::Indices(vec![0, 3, 15]),
            Response::Proof(vec![2; 9]),
            Response::error(ErrorCode::Gone, "expired"),
        ];
        for r in resps {
            assert_eq!(Response::decode(&r.encode()).unwrap(), r);
        }
        assert!(Request::decode(&[0x02, 1]).is_err());
        assert!(Response::decode(&[0x80, 0]).is_err());
    }
}
