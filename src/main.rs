#[derive(Debug, PartialEq)]
enum SerializeError {
    PayloadTooLarge,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone)]
enum Opcode {
    ReqMessage = 0x01,
    ResMessage = 0x81,
}

#[derive(Debug)]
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
            for i in self.payload.iter() {
                data.push(*i);
            }
            Ok(data)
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
}
