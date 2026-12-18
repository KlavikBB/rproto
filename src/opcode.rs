#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Opcode(u8);

impl Opcode {
    pub const REQ_MESSAGE: Opcode = Opcode(0x01);
    pub const RES_MESSAGE: Opcode = Opcode(0x81);
    const KNOWN_OPCODES: &[Opcode] = &[Self::REQ_MESSAGE, Self::RES_MESSAGE];

    pub fn is_known(&self) -> bool {
        Self::KNOWN_OPCODES.contains(self)
    }

    pub fn as_byte(&self) -> u8 {
        self.0
    }
    pub fn from_byte(byte: u8) -> Opcode {
        Opcode(byte)
    }
}
