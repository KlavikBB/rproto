use rproto::StatusCode;

#[test]
fn test_status_code_is_known() {
    let status_code = StatusCode::from_byte(0x00);
    assert!(status_code.is_known());
    assert_eq!(status_code.as_byte(), 0x00);

    let status_code = StatusCode::from_byte(0x01);
    assert!(status_code.is_known());
    assert_eq!(status_code.as_byte(), 0x01);

    let status_code = StatusCode::from_byte(0x02);
    assert!(status_code.is_known());
    assert_eq!(status_code.as_byte(), 0x02);

    let status_code = StatusCode::from_byte(0x03);
    assert!(status_code.is_known());
    assert_eq!(status_code.as_byte(), 0x03);
}

#[test]
fn test_status_code_is_unknown() {
    let status_code = StatusCode::from_byte(0x04);
    assert!(!status_code.is_known());
    assert_eq!(status_code.as_byte(), 0x04);

    let status_code = StatusCode::from_byte(0xFF);
    assert!(!status_code.is_known());
    assert_eq!(status_code.as_byte(), 0xFF);

    let status_code = StatusCode::from_byte(0x25);
    assert!(!status_code.is_known());
    assert_eq!(status_code.as_byte(), 0x25);
}
