use rproto::Frame;
use rproto::HandlerError;
use rproto::Opcode;
use rproto::{handle_request, handle_response};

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

#[test]
fn handle_response_ok() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::RES_MESSAGE, vec![0x00]).unwrap();

    assert_eq!(
        (handle_response(&request, &response).unwrap()).0.as_byte(),
        0x00
    );
}

#[test]
fn handle_response_error_status() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::RES_MESSAGE, vec![0x01]).unwrap();

    assert_eq!(
        (handle_response(&request, &response).unwrap()).0.as_byte(),
        0x01
    );
}

#[test]
fn handle_response_unknown_status() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::RES_MESSAGE, vec![0xFF]).unwrap();

    assert_eq!(
        (handle_response(&request, &response).unwrap()).0.as_byte(),
        0xFF
    );
}

#[test]
fn handle_response_expected_response() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    assert_eq!(
        handle_response(&request, &response).unwrap_err(),
        HandlerError::ExpectedResponse
    );
}

#[test]
fn handle_response_opcode_mismatch() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::from_byte(0xFF), vec![0xFF]).unwrap();

    assert_eq!(
        handle_response(&request, &response).unwrap_err(),
        HandlerError::OpcodeMismatch
    );
}

#[test]
fn handle_response_empty_payload() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::RES_MESSAGE, vec![]).unwrap();

    assert_eq!(
        handle_response(&request, &response).unwrap_err(),
        HandlerError::EmptyResponsePayload
    );
}

#[test]
fn handle_response_diagnostic_message() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::RES_MESSAGE, vec![0x01, 0x42, 0x61, 0x64]).unwrap();

    assert_eq!(
        (handle_response(&request, &response).unwrap()).0.as_byte(),
        0x01
    );
    assert_eq!((handle_response(&request, &response).unwrap()).1, "Bad");
}

#[test]
fn handle_response_diagnostic_utf8() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::RES_MESSAGE, vec![0x01, 0xD0, 0xAF]).unwrap();

    assert_eq!(
        (handle_response(&request, &response).unwrap()).0.as_byte(),
        0x01
    );
    assert_eq!((handle_response(&request, &response).unwrap()).1, "Я");
}

#[test]
fn handle_response_invalid_utf8() {
    let request = Frame::new(Opcode::REQ_MESSAGE, vec![0xFF]).unwrap();

    let response = Frame::new(Opcode::RES_MESSAGE, vec![0x01, 0xFF]).unwrap();

    match handle_response(&request, &response) {
        Ok(_) => panic!(),
        Err(err) => match err {
            HandlerError::InvalidResponseUtf8(utf8_err) => {
                assert_eq!(utf8_err.valid_up_to(), 0);
                assert_eq!(utf8_err.error_len(), Some(1));
            }
            _ => panic!(),
        },
    }
}
