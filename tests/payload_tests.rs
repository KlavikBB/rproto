use rproto::FrameError;
use rproto::StatusCode;
use rproto::build_response_payload;

#[test]
fn test_build_response_payload() {
    let status = StatusCode::from_byte(0x01);
    let message = "Bad";
    let payload = build_response_payload(status, message).unwrap();
    let mut expected = Vec::new();
    expected.push(0x01);
    expected.extend_from_slice(&[0x42, 0x61, 0x64]);

    assert_eq!(payload, expected);
}

#[test]
fn test_build_response_payload_empty_message() {
    let status = StatusCode::from_byte(0x01);
    let message = "";
    let payload = build_response_payload(status, message).unwrap();
    let mut expected = Vec::with_capacity(5);
    expected.push(0x01);

    assert_eq!(payload, expected);
}

#[test]
fn test_build_response_payload_max_length() {
    let status = StatusCode::from_byte(0x01);

    let message = "a".repeat(254);
    let payload = build_response_payload(status, message.as_str()).unwrap();
    let mut expected = Vec::new();
    expected.push(0x01);
    expected.extend_from_slice(vec![0x61; 254].as_slice());

    assert_eq!(payload, expected);
}

#[test]
fn test_build_response_payload_oversized() {
    let status = StatusCode::from_byte(0x01);

    let message = "a".repeat(255);
    let payload = build_response_payload(status, message.as_str()).unwrap_err();

    assert_eq!(payload, FrameError::PayloadTooLarge);
}

#[test]
fn test_build_response_payload_utf8() {
    let status = StatusCode::from_byte(0x01);

    let message = "Привет";
    let payload = build_response_payload(status, message).unwrap();

    let mut expected = Vec::new();
    expected.push(0x01);
    expected.extend_from_slice(&[
        0xD0, 0x9F, 0xD1, 0x80, 0xD0, 0xB8, 0xD0, 0xB2, 0xD0, 0xB5, 0xD1, 0x82,
    ]);

    assert_eq!(payload, expected);
}

#[test]
fn test_build_response_payload_oversized_utf8() {
    let status = StatusCode::from_byte(0x01);

    let message = "я".repeat(128);
    let payload = build_response_payload(status, message.as_str()).unwrap_err();

    assert_eq!(payload, FrameError::PayloadTooLarge);
}
