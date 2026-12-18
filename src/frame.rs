use crate::error::{DeserializeError, FrameError};
use crate::opcode::Opcode;

#[derive(Debug, PartialEq)]
pub struct Frame {
    opcode: Opcode,
    payload: Vec<u8>,
}

impl Frame {
    pub fn new(opcode: Opcode, payload: Vec<u8>) -> Result<Frame, FrameError> {
        if payload.len() > 255 {
            Err(FrameError::PayloadTooLarge)
        } else {
            Ok(Frame { opcode, payload })
        }
    }

    pub fn opcode(&self) -> Opcode {
        self.opcode
    }

    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut data = Vec::new();

        data.push(self.opcode.as_byte());
        data.push(self.payload.len() as u8);
        for byte in self.payload.iter() {
            data.push(*byte);
        }
        data
    }
    pub fn deserialize(data: &[u8]) -> Result<Frame, DeserializeError> {
        if data.len() < 2 {
            Err(DeserializeError::IncompleteHeader)
        } else if data[1] as usize != data.len() - 2 {
            Err(DeserializeError::PayloadLengthMismatch)
        } else {
            let opcode = Opcode::from_byte(data[0]);
            let payload = Vec::from(&data[2..(data[1] as usize) + 2]);
            let frame = Frame { opcode, payload };
            Ok(frame)
        }
    }
}
