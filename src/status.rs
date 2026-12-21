use std::fmt::{Display, Formatter, LowerHex, Result};

#[derive(Debug, PartialEq)]
pub struct StatusCode(u8);

impl StatusCode {
    pub const OK: StatusCode = StatusCode(0x00);
    pub const ERROR: StatusCode = StatusCode(0x01);
    pub const NA: StatusCode = StatusCode(0x02);
    pub const UNKNOWN_OPCODE: StatusCode = StatusCode(0x03);
    const KNOWN_STATUSES: &[StatusCode] = &[Self::OK, Self::ERROR, Self::NA, Self::UNKNOWN_OPCODE];

    pub fn is_known(&self) -> bool {
        Self::KNOWN_STATUSES.contains(self)
    }
    pub fn as_byte(&self) -> u8 {
        self.0
    }
    pub fn from_byte(byte: u8) -> StatusCode {
        StatusCode(byte)
    }
}

impl Display for StatusCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.as_byte())
    }
}

impl LowerHex for StatusCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{:02x}", self.as_byte())
    }
}
