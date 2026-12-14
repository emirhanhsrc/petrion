//! Huawei SPP framing: `5A | len:u16be | 00 | cmd:2 | (type len value)* | crc16`.

pub type Command = [u8; 2];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub cmd: Command,
    pub params: Vec<(u8, Vec<u8>)>,
}

impl Package {
    pub fn new(cmd: Command, params: Vec<(u8, Vec<u8>)>) -> Self {
        Self { cmd, params }
    }

    /// A read request: each wanted parameter with an empty value.
    pub fn read(cmd: Command, wanted: impl IntoIterator<Item = u8>) -> Self {
        Self::new(cmd, wanted.into_iter().map(|t| (t, Vec::new())).collect())
    }

    pub fn param(&self, kind: u8) -> Option<&[u8]> {
        self.params.iter().find(|(t, _)| *t == kind).map(|(_, v)| v.as_slice())
    }

    pub fn byte(&self, kind: u8) -> Option<u8> {
        match self.param(kind) {
            Some([b]) => Some(*b),
            _ => None,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut body = self.cmd.to_vec();
        for (kind, value) in &self.params {
            body.push(*kind);
            body.push(value.len() as u8);
            body.extend_from_slice(value);
        }
        let mut out = vec![0x5A];
        out.extend_from_slice(&((body.len() + 1) as u16).to_be_bytes());
        out.push(0);
        out.extend_from_slice(&body);
        let crc = crc16_xmodem(&out);
        out.extend_from_slice(&crc.to_be_bytes());
        out
    }

    /// Parse one complete frame. Returns `None` for malformed or corrupt input.
    pub fn decode(frame: &[u8]) -> Option<Self> {
        if frame.len() < 8 || frame[0] != 0x5A || frame[3] != 0 {
            return None;
        }
        let (body, crc) = frame.split_at(frame.len() - 2);
        if crc16_xmodem(body).to_be_bytes() != crc {
            return None;
        }
        let cmd = [body[4], body[5]];
        let mut params = Vec::new();
        let mut rest = &body[6..];
        while let [kind, len, tail @ ..] = rest {
            let value = tail.get(..*len as usize)?;
            params.push((*kind, value.to_vec()));
            rest = &tail[*len as usize..];
        }
        Some(Self { cmd, params })
    }
}

pub fn crc16_xmodem(data: &[u8]) -> u16 {
    data.iter().fold(0u16, |mut crc, byte| {
        crc ^= (*byte as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
        }
        crc
    })
}

/// Reassembles frames from an arbitrarily chunked byte stream.
#[derive(Default)]
pub struct Decoder {
    buffer: Vec<u8>,
}

impl Decoder {
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Package> {
        self.buffer.extend_from_slice(bytes);
        let mut out = Vec::new();
        loop {
            let start = self.buffer.iter().position(|b| *b == 0x5A).unwrap_or(self.buffer.len());
            self.buffer.drain(..start);
            if self.buffer.len() < 3 {
                return out;
            }
            let total = u16::from_be_bytes([self.buffer[1], self.buffer[2]]) as usize + 5;
            if total > 2048 {
                self.buffer.remove(0); // not a real header, resynchronise
                continue;
            }
            if self.buffer.len() < total {
                return out;
            }
            let frame: Vec<u8> = self.buffer.drain(..total).collect();
            out.extend(Package::decode(&frame));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    // Vectors from OpenFreebuds' test suite.
    #[test]
    fn encodes_known_requests() {
        assert_eq!(Package::read([0x01, 0x08], [1, 2, 3]).encode(), hex("5a0009000108010002000300fbb9"));
        assert_eq!(Package::read([0x2b, 0x11], [1]).encode(), hex("5a0005002b110100772a"));
        assert_eq!(Package::new([0x2b, 0x10], vec![(1, vec![1])]).encode(), hex("5a0006002b10010101a956"));
    }

    #[test]
    fn decodes_split_and_joined_frames() {
        let frame = hex("5a0006002b11010100cfc3");
        let mut decoder = Decoder::default();
        assert!(decoder.feed(&frame[..4]).is_empty());
        let mut rest = frame[4..].to_vec();
        rest.extend_from_slice(&frame);
        let packages = decoder.feed(&rest);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].byte(1), Some(0));
    }

    #[test]
    fn rejects_corrupt_frames() {
        let mut frame = hex("5a0006002b11010100cfc3");
        frame[8] ^= 1;
        assert_eq!(Package::decode(&frame), None);
    }
}
