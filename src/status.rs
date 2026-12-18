#[derive(PartialEq)]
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
