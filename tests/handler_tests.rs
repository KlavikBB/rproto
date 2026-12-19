use rproto::Frame;
use rproto::HandlerError;
use rproto::Opcode;
use rproto::handle_request;

#[test]
fn test_handle_message_request() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![0x48, 0x65, 0x6C, 0x6C, 0x6F]).unwrap();

    let expected = Frame::new(Opcode::RES_MESSAGE, vec![0x00]).unwrap();

    assert_eq!(handle_request(&message).unwrap(), expected);
}

#[test]
fn test_handle_empty_request() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![]).unwrap();

    let expected = Frame::new(Opcode::RES_MESSAGE, vec![0x00]).unwrap();

    assert_eq!(handle_request(&message).unwrap(), expected);
}

#[test]
fn test_handle_unknown_opcode() {
    let message = Frame::new(Opcode::from_byte(0x25), vec![]).unwrap();

    let expected = Frame::new(Opcode::from_byte(0xA5), vec![0x03]).unwrap();

    assert_eq!(handle_request(&message).unwrap(), expected);
}

#[test]
fn test_handle_invalid_utf8() {
    let message = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let expected = Frame::new(Opcode::RES_MESSAGE, vec![0x01]).unwrap();

    assert_eq!(handle_request(&message).unwrap(), expected);
}

#[test]
fn test_handle_unknown_opcode_invalid_utf8() {
    let message = Frame::new(Opcode::from_byte(0x25), vec![0xFF]).unwrap();

    let expected = Frame::new(Opcode::from_byte(0xA5), vec![0x03]).unwrap();

    assert_eq!(handle_request(&message).unwrap(), expected);
}

#[test]
fn test_handle_unexpected_response() {
    let message = Frame::new(Opcode::from_byte(0x81), vec![0x00]).unwrap();

    assert_eq!(
        handle_request(&message).unwrap_err(),
        HandlerError::ExpectedRequest
    );
}
