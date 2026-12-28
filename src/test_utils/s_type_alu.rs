//! S-type store instructions
//!
//! Store operations (opcode STORE). They write the low 1, 2 or 4 bytes of rs2
//! to memory at rs1 + imm, in little-endian order; funct3 selects the width
//! (sb/sh/sw). The 12-bit immediate is split into imm[11:5] (bits 31:25) and
//! imm[4:0] (bits 11:7), because S-type has no rd field.

use super::*;

const TEST_MEM_SIZE: usize = 0x2000;
/// The middle of memory, so that any 12-bit offset (-2048..=2047) stays in range.
const TEST_BASE_ADDR: u32 = (TEST_MEM_SIZE as u32) / 2;

// Encodes an S-type instruction (a tiny test-only assembler).
fn encode_s_inst(imm: i32, rs2: usize, rs1: usize, funct3: u32, opcode: u32) -> u32 {
    debug_assert!((-2048..=2047).contains(&imm));

    let imm7: u32 = (imm as u32) & IMM7_MASK;
    let imm5: u32 = (imm as u32) & IMM5_MASK;

    (imm7 << IMM7_SHIFT)
        | ((rs2 as u32) << RS2_SHIFT)
        | ((rs1 as u32) << RS1_SHIFT)
        | (funct3 << FUNCT3_SHIFT)
        | (imm5 << IMM5_SHIFT)
        | (opcode << OPCODE_SHIFT)
}

/// Executes a single `op x2, imm(x1)` with x1 = rs1_val, x2 = rs2_val, and returns
/// the 4 bytes at x1 + imm, read back as a little-endian word.
fn execute_s_inst(imm: i32, rs2_val: u32, rs1_val: u32, funct3: u32) -> u32 {
    let mut cpu = Cpu::new(TEST_MEM_SIZE);

    // Fill memory with 0xff so that a store writing more bytes than its width
    // (e.g. zeroing the upper bytes on sb/sh) shows up in the result.
    for i in 0..TEST_MEM_SIZE {
        cpu.mem[i] = 0xff;
    }

    cpu.regs[1] = rs1_val;
    cpu.regs[2] = rs2_val;
    let inst = encode_s_inst(imm, 2, 1, funct3, OP_STORE);
    cpu.mem[0..4].copy_from_slice(&inst.to_le_bytes());
    cpu.step();
    assert_eq!(cpu.pc, 4, "pc should advance by 4");

    let addr = rs1_val.wrapping_add(imm as u32) as usize;
    u32::from_le_bytes([
        cpu.mem[addr],
        cpu.mem[addr + 1],
        cpu.mem[addr + 2],
        cpu.mem[addr + 3],
    ])
}

/// Checks the encoder itself against hand-assembled machine code.
#[test]
fn encodings_match_spec() {
    assert_eq!(encode_s_inst(0, 2, 1, F3_SB, OP_STORE), 0x0020_8023); // sb x2, 0(x1)
    assert_eq!(encode_s_inst(0, 2, 1, F3_SH, OP_STORE), 0x0020_9023); // sh x2, 0(x1)
    assert_eq!(encode_s_inst(0, 2, 1, F3_SW, OP_STORE), 0x0020_A023); // sw x2, 0(x1)
    assert_eq!(encode_s_inst(4, 2, 1, F3_SW, OP_STORE), 0x0020_A223); // sw x2, 4(x1)      imm[4:0] only
    assert_eq!(encode_s_inst(32, 2, 1, F3_SW, OP_STORE), 0x0220_A023); // sw x2, 32(x1)    imm[5] only
    assert_eq!(encode_s_inst(-4, 2, 1, F3_SW, OP_STORE), 0xFE20_AE23); // sw x2, -4(x1)
    assert_eq!(encode_s_inst(2047, 2, 1, F3_SW, OP_STORE), 0x7E20_AFA3); // sw x2, 2047(x1)  largest
    assert_eq!(encode_s_inst(-2048, 2, 1, F3_SW, OP_STORE), 0x8020_A023); // sw x2, -2048(x1) smallest
    assert_eq!(encode_s_inst(-1, 31, 31, F3_SB, OP_STORE), 0xFFFF_8FA3); // sb x31, -1(x31)  all fields max
    assert_eq!(encode_s_inst(0x123, 3, 4, F3_SH, OP_STORE), 0x1232_11A3); // sh x3, 291(x4)   rs1 != rs2 ordering
}

#[test]
fn sb() {
    assert_eq!(
        execute_s_inst(0, 0x1234_5678, TEST_BASE_ADDR, F3_SB),
        0xffff_ff78
    );
    assert_eq!(
        execute_s_inst(2047, 0x1234_5678, TEST_BASE_ADDR, F3_SB),
        0xffff_ff78
    );
    assert_eq!(
        execute_s_inst(-2048, 0x1234_5678, TEST_BASE_ADDR, F3_SB),
        0xffff_ff78
    );
}

#[test]
fn sh() {
    assert_eq!(
        execute_s_inst(0, 0x1234_5678, TEST_BASE_ADDR, F3_SH),
        0xffff_5678
    );
    assert_eq!(
        execute_s_inst(2047, 0x1234_5678, TEST_BASE_ADDR, F3_SH),
        0xffff_5678
    );
    assert_eq!(
        execute_s_inst(-2048, 0x1234_5678, TEST_BASE_ADDR, F3_SH),
        0xffff_5678
    );
}

#[test]
fn sw() {
    assert_eq!(
        execute_s_inst(0, 0x1234_5678, TEST_BASE_ADDR, F3_SW),
        0x1234_5678
    );
    assert_eq!(
        execute_s_inst(2047, 0x1234_5678, TEST_BASE_ADDR, F3_SW),
        0x1234_5678
    );
    assert_eq!(
        execute_s_inst(-2048, 0x1234_5678, TEST_BASE_ADDR, F3_SW),
        0x1234_5678
    );
}

type MakeSInst = fn(usize, usize, i32) -> DecodedInst; // rs2, rs1, imm

#[test]
fn decode_s_inst() {
    let cases: [(&str, u32, MakeSInst); 3] = [
        ("sb", F3_SB, |rs2, rs1, imm| DecodedInst::Sb {
            rs2,
            rs1,
            imm,
        }),
        ("sh", F3_SH, |rs2, rs1, imm| DecodedInst::Sh {
            rs2,
            rs1,
            imm,
        }),
        ("sw", F3_SW, |rs2, rs1, imm| DecodedInst::Sw {
            rs2,
            rs1,
            imm,
        }),
    ];

    for (name, funct3, make_s_inst) in cases {
        for (rs2, rs1, imm) in [(1, 2, 1), (1, 2, 2047), (1, 2, -2048), (1, 2, 0)] {
            let inst = encode_s_inst(imm, rs2, rs1, funct3, OP_STORE);
            assert_eq!(
                decode(inst),
                Ok(make_s_inst(rs2, rs1, imm)),
                "{name}, rs2:{rs2}, rs1:{rs1}, imm:{imm}"
            );
        }
    }
}

#[test]
fn decode_unknown_s_inst() {
    // Unknown funct3: 0b011 is sd, which exists only on RV64.
    let inst = encode_s_inst(1, 2, 1, 0b011, OP_STORE);
    assert_eq!(decode(inst), Err(inst));
}

#[test]
#[should_panic(expected = "store out of bounds")]
fn sw_out_of_bounds() {
    execute_s_inst(0, 0x1234_5678, TEST_MEM_SIZE as u32, F3_SW);
}
