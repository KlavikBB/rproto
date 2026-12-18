use rproto::Opcode;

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

#[test]
fn test_opcode_is_request() {
    let opcode = Opcode::from_byte(0x01);
    assert!(opcode.is_request());
    let opcode = Opcode::from_byte(0x81);
    assert!(!opcode.is_request());
    let opcode = Opcode::from_byte(0x25);
    assert!(opcode.is_request());
    let opcode = Opcode::from_byte(0xA5);
    assert!(!opcode.is_request());
    let opcode = Opcode::from_byte(0x00);
    assert!(opcode.is_request());
    let opcode = Opcode::from_byte(0xFF);
    assert!(!opcode.is_request());
}

#[test]
fn test_opcode_is_response() {
    let opcode = Opcode::from_byte(0x01);
    assert!(!opcode.is_response());
    let opcode = Opcode::from_byte(0x81);
    assert!(opcode.is_response());
    let opcode = Opcode::from_byte(0x25);
    assert!(!opcode.is_response());
    let opcode = Opcode::from_byte(0xA5);
    assert!(opcode.is_response());
    let opcode = Opcode::from_byte(0x00);
    assert!(!opcode.is_response());
    let opcode = Opcode::from_byte(0xFF);
    assert!(opcode.is_response());
}

#[test]
fn test_opcode_operation_id() {
    let opcode = Opcode::from_byte(0x01);
    assert_eq!(opcode.operation_id(), 0x01);
    let opcode = Opcode::from_byte(0x81);
    assert_eq!(opcode.operation_id(), 0x01);
    let opcode = Opcode::from_byte(0x25);
    assert_eq!(opcode.operation_id(), 0x25);
    let opcode = Opcode::from_byte(0xA5);
    assert_eq!(opcode.operation_id(), 0x25);
    let opcode = Opcode::from_byte(0x00);
    assert_eq!(opcode.operation_id(), 0x00);
    let opcode = Opcode::from_byte(0xFF);
    assert_eq!(opcode.operation_id(), 0x7F);
}

#[test]
fn test_opcode_to_response() {
    let opcode = Opcode::from_byte(0x01);
    let expected = Opcode::from_byte(0x81);
    assert_eq!(opcode.to_response(), expected);

    let opcode = Opcode::from_byte(0x81);
    let expected = Opcode::from_byte(0x81);
    assert_eq!(opcode.to_response(), expected);

    let opcode = Opcode::from_byte(0x25);
    let expected = Opcode::from_byte(0xA5);
    assert_eq!(opcode.to_response(), expected);

    let opcode = Opcode::from_byte(0xA5);
    let expected = Opcode::from_byte(0xA5);
    assert_eq!(opcode.to_response(), expected);

    let opcode = Opcode::from_byte(0x00);
    let expected = Opcode::from_byte(0x80);
    assert_eq!(opcode.to_response(), expected);

    let opcode = Opcode::from_byte(0x7F);
    let expected = Opcode::from_byte(0xFF);
    assert_eq!(opcode.to_response(), expected);

    let opcode = Opcode::from_byte(0xFF);
    let expected = Opcode::from_byte(0xFF);
    assert_eq!(opcode.to_response(), expected);
}
