use super::*;

const TEST_MEM_SIZE: usize = 32;

#[test]
fn rw8() {
    let mut cpu = Cpu::new(TEST_MEM_SIZE);

    cpu.write_u8(0, 1);
    assert_eq!(cpu.read_u8(0), Some(1));
    cpu.write_u8(1, 0xff);
    assert_eq!(cpu.read_u8(1), Some(255));
    cpu.write_u8(31, 0xff);
    assert_eq!(cpu.read_u8(31), Some(255));
}

#[test]
fn rw16() {
    let mut cpu = Cpu::new(TEST_MEM_SIZE);

    cpu.write_u16(0, 1);
    assert_eq!(cpu.read_u16(0), Some(1));
    cpu.write_u16(1, 0x00ff);
    assert_eq!(cpu.read_u16(1), Some(255));
    cpu.write_u16(30, 0xffff);
    assert_eq!(cpu.read_u16(30), Some(65535));
}

#[test]
fn rw32() {
    let mut cpu = Cpu::new(TEST_MEM_SIZE);

    assert_eq!(cpu.write_u32(0, 1), Some(()));
    assert_eq!(cpu.read_u32(0), Some(1));
    assert_eq!(cpu.write_u32(1, 0x0000_00ff), Some(()));
    assert_eq!(cpu.read_u32(1), Some(0xff));
    assert_eq!(cpu.write_u32(28, 0xffff_ffff), Some(()));
    assert_eq!(cpu.read_u32(28), Some(0xffff_ffff));
}

#[test]
fn write_8_read_16_32() {
    let mut cpu = Cpu::new(TEST_MEM_SIZE);

    cpu.write_u8(0, 1);
    cpu.write_u8(1, 2);
    cpu.write_u8(2, 3);
    cpu.write_u8(3, 4);
    assert_eq!(cpu.read_u16(0), Some(0x201));
    assert_eq!(cpu.read_u32(0), Some(0x0403_0201));
}

#[test]
fn invalid_mem_access() {
    let mut cpu = Cpu::new(TEST_MEM_SIZE);

    assert_eq!(cpu.read_u8(32), None);
    assert_eq!(cpu.read_u16(31), None);
    assert_eq!(cpu.read_u32(30), None);
    assert_eq!(cpu.write_u8(32, 1), None);
    assert_eq!(cpu.write_u16(31, 1), None);
    assert_eq!(cpu.write_u32(30, 1), None);

    assert!(cpu.mem.iter().all(|&b| b == 0));
}
