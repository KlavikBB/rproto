use rproto::{DeserializeError, Frame, FrameError, Opcode};

#[test]
fn test_serialize_request() {
    let message = Frame::new(Opcode::REQ_MESSAGE, "Hello".as_bytes().to_vec()).unwrap();
    let expected = vec![0x01, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f];
    assert_eq!(message.serialize(), expected)
}

#[test]
fn test_serialize_empty_request() {
    let message = Frame::new(Opcode::REQ_MESSAGE, "".as_bytes().to_vec()).unwrap();
    let expected = vec![0x01, 0x00];
    assert_eq!(message.serialize(), expected)
}

#[test]
fn test_serialize_response() {
    let message = Frame::new(Opcode::RES_MESSAGE, vec![0x00]).unwrap();
    let expected = vec![0x81, 0x01, 0x00];
    assert_eq!(message.serialize(), expected)
}

#[test]
fn test_serialize_max_payload() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![0; 255]).unwrap();
    let mut expected = vec![0x01, 0xFF];
    expected.resize(257, 0);
    assert_eq!(message.serialize(), expected)
}

#[test]
fn test_new_oversized_payload() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![0; 256]);
    assert_eq!(message, Err(FrameError::PayloadTooLarge))
}

#[test]
fn test_deserialize_request() {
    let message = Frame::deserialize(&[0x01, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f]);
    let expected = Frame::new(Opcode::REQ_MESSAGE, "Hello".as_bytes().to_vec()).unwrap();
    assert_eq!(message, Ok(expected));
}

#[test]
fn test_deserialize_empty_request() {
    let message = Frame::deserialize(&[0x01, 0x00]);
    let expected = Frame::new(Opcode::REQ_MESSAGE, "".as_bytes().to_vec()).unwrap();
    assert_eq!(message, Ok(expected));
}

#[test]
fn test_deserialize_response() {
    let message = Frame::deserialize(&[0x81, 0x01, 0x00]);
    let expected = Frame::new(Opcode::RES_MESSAGE, [0x00].to_vec()).unwrap();
    assert_eq!(message, Ok(expected));
}

#[test]
fn test_deserialize_max_payload() {
    let mut input = vec![0x01, 0xFF];
    input.resize(257, 0);
    let message = Frame::deserialize(&input);
    let expected = Frame::new(Opcode::REQ_MESSAGE, vec![0; 255]).unwrap();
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
    let expected = Frame::new(Opcode::from_byte(0x02), vec![0; 0]).unwrap();
    assert!(!message.opcode().is_known());
    assert_eq!(message, expected);
}

#[test]
fn test_serialize_unknown_opcode() {
    let message = Frame::new(Opcode::from_byte(0xFF), "Hello".as_bytes().to_vec()).unwrap();
    let expected = vec![0xFF, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f];
    assert_eq!(message.serialize(), expected)
}
