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
