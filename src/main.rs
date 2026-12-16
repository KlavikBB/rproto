#[derive(Debug, PartialEq)]
enum SerializeError {
    PayloadTooLarge,
}

#[derive(Debug, PartialEq)]
enum DeserializeError {
    UnknownOpcode,
    IncompleteHeader,
    PayloadLengthMismatch,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq)]
enum Opcode {
    ReqMessage = 0x01,
    ResMessage = 0x81,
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

            data.push(self.opcode as u8);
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
            let opcode = match data[0] {
                byte if byte == Opcode::ReqMessage as u8 => Opcode::ReqMessage,
                byte if byte == Opcode::ResMessage as u8 => Opcode::ResMessage,
                _ => return Err(DeserializeError::UnknownOpcode),
            };
            let payload = Vec::from(&data[2..(data[1] as usize) + 2]);
            let frame = Frame {
                opcode: opcode,
                payload: payload,
            };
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
            opcode: Opcode::ReqMessage,
            payload: "Hello".as_bytes().to_vec(),
        };
        let expected = vec![0x01, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f];
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_serialize_empty_request() {
        let message = Frame {
            opcode: Opcode::ReqMessage,
            payload: "".as_bytes().to_vec(),
        };
        let expected = vec![0x01, 0x00];
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_serialize_response() {
        let message = Frame {
            opcode: Opcode::ResMessage,
            payload: vec![0x00],
        };
        let expected = vec![0x81, 0x01, 0x00];
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_serialize_max_payload() {
        let message = Frame {
            opcode: Opcode::ReqMessage,
            payload: vec![0; 255],
        };
        let mut expected = vec![0x01, 0xFF];
        expected.resize(257, 0);
        assert_eq!(message.serialize(), Ok(expected))
    }

    #[test]
    fn test_serialize_oversized_payload() {
        let message = Frame {
            opcode: Opcode::ReqMessage,
            payload: vec![0; 256],
        };
        assert_eq!(message.serialize(), Err(SerializeError::PayloadTooLarge))
    }

    #[test]
    fn test_deserialize_request() {
        let message = Frame::deserialize(&[0x01, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f]);
        let expected = Frame {
            opcode: Opcode::ReqMessage,
            payload: "Hello".as_bytes().to_vec(),
        };
        assert_eq!(message, Ok(expected));
    }

    #[test]
    fn test_deserialize_empty_request() {
        let message = Frame::deserialize(&[0x01, 0x00]);
        let expected = Frame {
            opcode: Opcode::ReqMessage,
            payload: "".as_bytes().to_vec(),
        };
        assert_eq!(message, Ok(expected));
    }

    #[test]
    fn test_deserialize_response() {
        let message = Frame::deserialize(&[0x81, 0x01, 0x00]);
        let expected = Frame {
            opcode: Opcode::ResMessage,
            payload: [0x00].to_vec(),
        };
        assert_eq!(message, Ok(expected));
    }

    #[test]
    fn test_deserialize_max_payload() {
        let mut data_vec = vec![0x01, 0xFF];
        data_vec.resize(257, 0);
        let message = Frame::deserialize(&data_vec);
        let expected = Frame {
            opcode: Opcode::ReqMessage,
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
        let message = Frame::deserialize(&[0x02, 0x00]);
        assert_eq!(message, Err(DeserializeError::UnknownOpcode));
    }
}
