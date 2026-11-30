use std::fs;
extern crate kaitai_struct;
use self::kaitai_struct::*;
use rust::formats::switch_manual_enum_invalid::*;

#[test]
fn test_switch_manual_enum_invalid() -> KResult<()> {
    let bytes = fs::read("../../src/enum_negative.bin").unwrap();
    let _io = BytesReader::from(bytes);
    let r: OptRc<SwitchManualEnumInvalid> = SwitchManualEnumInvalid::read_into(&_io, None, None)?;

    assert_eq!(r.opcodes().len(), 2);
    let n: i64 = (&*r.opcodes()[0 as usize].code()).into();
    assert_eq!(n, 255);
    assert!(r.opcodes()[0 as usize].body().is_none());
    assert_eq!(*r.opcodes()[1 as usize].code(), SwitchManualEnumInvalid_Opcode_CodeEnum::Foo);
    assert!(r.opcodes()[1 as usize].body().is_none());
    Ok(())
}
