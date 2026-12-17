#[derive(Debug, PartialEq)]
enum SerializeError {
    PayloadTooLarge,
}

#[derive(Debug, PartialEq)]
enum DeserializeError {
    IncompleteHeader,
    PayloadLengthMismatch,
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Opcode(u8);

impl Opcode {
    const REQ_MESSAGE: Opcode = Opcode(0x01);
    const RES_MESSAGE: Opcode = Opcode(0x81);
    const KNOWN_OPCODES: &[Opcode] = &[Self::REQ_MESSAGE, Self::RES_MESSAGE];

    fn is_known(&self) -> bool {
        Self::KNOWN_OPCODES.contains(self)
    }

    fn as_byte(&self) -> u8 {
        self.0
    }
    fn from_byte(byte: u8) -> Opcode {
        Opcode(byte)
    }
}

#[derive(Debug, PartialEq)]
struct Frame {
    opcode: Opcode,
    payload: Vec<u8>,
}

impl Frame {
    fn serialize(&self) -> Result<Vec<u8>, SerializeError> {
        if self.payload.len() > 255 {
            Err(SerializeError::PayloadTooLarge)
        } else {
            let mut data = Vec::new();

            data.push(self.opcode.as_byte());
            data.push(self.payload.len() as u8);
            for byte in self.payload.iter() {
                data.push(*byte);
            }
            Ok(data)
        }
    }
    fn deserialize(data: &[u8]) -> Result<Frame, DeserializeError> {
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

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_request() {
        let message = Frame {
            opcode: Opcode::REQ_MESSAGE,
            payload: "Hello".as_bytes().to_vec(),
        };
        let expected = vec![0x01, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f];
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_serialize_empty_request() {
        let message = Frame {
            opcode: Opcode::REQ_MESSAGE,
            payload: "".as_bytes().to_vec(),
        };
        let expected = vec![0x01, 0x00];
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_serialize_response() {
        let message = Frame {
            opcode: Opcode::RES_MESSAGE,
            payload: vec![0x00],
        };
        let expected = vec![0x81, 0x01, 0x00];
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_serialize_max_payload() {
        let message = Frame {
            opcode: Opcode::REQ_MESSAGE,
            payload: vec![0; 255],
        };
        let mut expected = vec![0x01, 0xFF];
        expected.resize(257, 0);
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_serialize_oversized_payload() {
        let message = Frame {
            opcode: Opcode::REQ_MESSAGE,
            payload: vec![0; 256],
        };
        assert_eq!(message.serialize(), Err(SerializeError::PayloadTooLarge))
    }

    #[test]
    fn test_deserialize_request() {
        let message = Frame::deserialize(&[0x01, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f]);
        let expected = Frame {
            opcode: Opcode::REQ_MESSAGE,
            payload: "Hello".as_bytes().to_vec(),
        };
        assert_eq!(message, Ok(expected));
    }

    #[test]
    fn test_deserialize_empty_request() {
        let message = Frame::deserialize(&[0x01, 0x00]);
        let expected = Frame {
            opcode: Opcode::REQ_MESSAGE,
            payload: "".as_bytes().to_vec(),
        };
        assert_eq!(message, Ok(expected));
    }

    #[test]
    fn test_deserialize_response() {
        let message = Frame::deserialize(&[0x81, 0x01, 0x00]);
        let expected = Frame {
            opcode: Opcode::RES_MESSAGE,
            payload: [0x00].to_vec(),
        };
        assert_eq!(message, Ok(expected));
    }

    #[test]
    fn test_deserialize_max_payload() {
        let mut input = vec![0x01, 0xFF];
        input.resize(257, 0);
        let message = Frame::deserialize(&input);
        let expected = Frame {
            opcode: Opcode::REQ_MESSAGE,
            payload: vec![0; 255],
        };
        assert_eq!(message, Ok(expected));
    }

    #[test]
    fn test_deserialize_empty_input() {
        let message = Frame::deserialize(&[]);
        assert_eq!(message, Err(DeserializeError::IncompleteHeader));
    }

    #[test]
    fn test_deserialize_incomplete_header() {
        let message = Frame::deserialize(&[0x01]);
        assert_eq!(message, Err(DeserializeError::IncompleteHeader));
    }

    #[test]
    fn test_deserialize_truncated_payload() {
        let message = Frame::deserialize(&[0x01, 0x05, 0x00, 0x00]);
        assert_eq!(message, Err(DeserializeError::PayloadLengthMismatch));
    }

    #[test]
    fn test_deserialize_excess_payload() {
        let message = Frame::deserialize(&[0x01, 0x02, 0x00, 0x00, 0x00]);
        assert_eq!(message, Err(DeserializeError::PayloadLengthMismatch));
    }

    #[test]
    fn test_deserialize_unknown_opcode() {
        let message = Frame::deserialize(&[0x02, 0x00]).unwrap();
        let expected = Frame {
            opcode: Opcode::from_byte(0x02),
            payload: vec![0; 0],
        };
        assert!(!message.opcode.is_known());
        assert_eq!(message, expected);
    }

    #[test]
    fn test_serialize_unknown_opcode() {
        let message = Frame {
            opcode: Opcode::from_byte(0xFF),
            payload: "Hello".as_bytes().to_vec(),
        };
        let expected = vec![0xFF, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f];
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_opcode_is_known() {
        let opcode = Opcode::from_byte(0x01);
        assert!(opcode.is_known());
        assert_eq!(opcode.as_byte(), 0x01);
        let opcode = Opcode::from_byte(0x81);
        assert!(opcode.is_known());
        assert_eq!(opcode.as_byte(), 0x81);
    }

    #[test]
    fn test_opcode_is_unknown() {
        let opcode = Opcode::from_byte(0x02);
        assert!(!opcode.is_known());
        assert_eq!(opcode.as_byte(), 0x02);
        let opcode = Opcode::from_byte(0xFF);
        assert!(!opcode.is_known());
        assert_eq!(opcode.as_byte(), 0xFF);
    }
}
