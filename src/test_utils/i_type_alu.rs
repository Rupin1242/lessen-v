//! ---- I-type arithmetic, logic and shift instructions ----
//!
//! Register-immediate operations (opcode OP-IMM). The second operand is a
//! sign-extended 12-bit immediate; shifts use its low 5 bits as shamt.

use super::*;

/// SRAI is distinguished from SRLI by imm[11:5] = 0b0100000.
const SRAI_FLAG: i32 = 0b0100_0000_0000;

// Encodes an I-type instruction (a tiny test-only assembler).
fn encode_i_inst(imm: i32, rs1: usize, funct3: u32, rd: usize, opcode: u32) -> u32 {
    debug_assert!((-2048..=2047).contains(&imm));

    let imm12: u32 = (imm as u32) & IMM12_MASK;
    (imm12 << IMM12_SHIFT)
        | ((rs1 as u32) << RS1_SHIFT)
        | (funct3 << FUNCT3_SHIFT)
        | ((rd as u32) << RD_SHIFT)
        | (opcode << OPCODE_SHIFT)
}

/// Executes a single `op x2, x1, imm` with x1 = rs1_val and returns x2.
fn execute_i_inst(funct3: u32, rs1_val: u32, imm: i32) -> u32 {
    let mut cpu = Cpu::new(64);
    cpu.regs[1] = rs1_val;
    let inst = encode_i_inst(imm, 1, funct3, 2, OP_IMM);
    cpu.mem[0..4].copy_from_slice(&inst.to_le_bytes());
    cpu.step();
    assert_eq!(cpu.pc, 4, "pc should advance by 4");
    cpu.regs[2]
}

/// Checks the encoder itself against hand-assembled machine code.
#[test]
#[rustfmt::skip]
fn encodings_match_spec() {
    assert_eq!(encode_i_inst(5, 0, F3_ADD_SUB, 1, OP_IMM), 0x00500093); // addi  x1, x0, 5
    assert_eq!(encode_i_inst(-3, 1, F3_ADD_SUB, 2, OP_IMM), 0xFFD08113); // addi  x2, x1, -3
    assert_eq!(encode_i_inst(-1, 1, F3_SLT, 2, OP_IMM), 0xFFF0A113); // slti  x2, x1, -1
    assert_eq!(encode_i_inst(-1, 1, F3_SLTU, 2, OP_IMM), 0xFFF0B113); // sltiu x2, x1, -1
    assert_eq!(encode_i_inst(-1, 1, F3_XOR, 2, OP_IMM), 0xFFF0C113); // xori  x2, x1, -1
    assert_eq!(encode_i_inst(0x7FF, 1, F3_OR, 2, OP_IMM), 0x7FF0E113); // ori   x2, x1, 2047
    assert_eq!(encode_i_inst(-16, 1, F3_AND, 2, OP_IMM), 0xFF00F113); // andi  x2, x1, -16
    assert_eq!(encode_i_inst(31, 1, F3_SLL, 2, OP_IMM), 0x01F09113); // slli  x2, x1, 31
    assert_eq!(encode_i_inst(31, 1, F3_SRL_SRA, 2, OP_IMM), 0x01F0D113); // srli  x2, x1, 31
    assert_eq!(encode_i_inst(SRAI_FLAG | 31, 1, F3_SRL_SRA, 2, OP_IMM), 0x41F0D113); // srai  x2, x1, 31
}

#[test]
fn addi() {
    assert_eq!(execute_i_inst(F3_ADD_SUB, 0, 5), 5);
    assert_eq!(execute_i_inst(F3_ADD_SUB, 5, -3), 2); // negative immediate
}

/// Runs two instructions in a row: the second one reads the result of the first.
#[test]
fn addi_sequence() {
    let mut cpu = Cpu::new(64);
    let inst1 = encode_i_inst(5, 0, F3_ADD_SUB, 1, OP_IMM); // addi x1, x0, 5
    let inst2 = encode_i_inst(-3, 1, F3_ADD_SUB, 2, OP_IMM); // addi x2, x1, -3
    cpu.mem[0..4].copy_from_slice(&inst1.to_le_bytes());
    cpu.mem[4..8].copy_from_slice(&inst2.to_le_bytes());

    cpu.step();
    cpu.step();

    assert_eq!(cpu.regs[1], 5);
    assert_eq!(cpu.regs[2], 2);
    assert_eq!(cpu.pc, 8);
}

#[test]
fn slti() {
    assert_eq!(execute_i_inst(F3_SLT, 5, 10), 1);
    assert_eq!(execute_i_inst(F3_SLT, 10, 5), 0);
    assert_eq!(execute_i_inst(F3_SLT, 5, 5), 0); // equal values give 0
    assert_eq!(execute_i_inst(F3_SLT, (-1i32) as u32, 0), 1); // signed: -1 < 0
    assert_eq!(execute_i_inst(F3_SLT, 0, -1), 0); // signed: 0 < -1 is false
    assert_eq!(execute_i_inst(F3_SLT, 0x8000_0000, -2048), 1); // i32::MIN < -2048
}

#[test]
fn sltiu() {
    assert_eq!(execute_i_inst(F3_SLTU, 5, 10), 1);
    assert_eq!(execute_i_inst(F3_SLTU, 10, 5), 0);
    assert_eq!(execute_i_inst(F3_SLTU, 0xFFFF_FFFF, 0), 0); // unsigned: max < 0 is false
    // The immediate is sign-extended first, then compared as unsigned: -1 -> 0xFFFF_FFFF
    assert_eq!(execute_i_inst(F3_SLTU, 0, -1), 1);
    assert_eq!(execute_i_inst(F3_SLTU, 0xFFFF_FFFE, -1), 1);
    // `sltiu rd, rs, 1` is `seqz` (1 if rs == 0)
    assert_eq!(execute_i_inst(F3_SLTU, 0, 1), 1);
    assert_eq!(execute_i_inst(F3_SLTU, 7, 1), 0);
}

#[test]
fn xori() {
    assert_eq!(execute_i_inst(F3_XOR, 0x0F0F_0F0F, 0x0FF), 0x0F0F_0FF0);
    assert_eq!(execute_i_inst(F3_XOR, 0x1234_5678, -1), 0xEDCB_A987); // `xori -1` is `not`
}

#[test]
fn ori() {
    assert_eq!(execute_i_inst(F3_OR, 0xF000_0000, 0x00F), 0xF000_000F);
    assert_eq!(execute_i_inst(F3_OR, 0, -2048), 0xFFFF_F800); // the immediate is sign-extended
}

#[test]
fn andi() {
    assert_eq!(execute_i_inst(F3_AND, 0x1234_5678, 0x0FF), 0x0000_0078);
    assert_eq!(execute_i_inst(F3_AND, 0x1234_5678, -16), 0x1234_5670); // clears the low 4 bits
}

#[test]
fn slli() {
    assert_eq!(execute_i_inst(F3_SLL, 1, 0), 1); // shamt = 0
    assert_eq!(execute_i_inst(F3_SLL, 1, 31), 0x8000_0000);
    assert_eq!(execute_i_inst(F3_SLL, 0x8000_0001, 1), 0x0000_0002); // high bits are discarded
}

/// SLLI requires imm[11:5] = 0b0000000.
#[test]
#[should_panic(expected = "Unknown instruction")]
fn slli_with_invalid_funct7_panics() {
    execute_i_inst(F3_SLL, 1, -2048); // imm[11:5] = 0b1000000
}

/// On RV32I a shift amount of 32 or more (imm[5] = 1) is illegal.
#[test]
#[should_panic(expected = "Unknown instruction")]
fn slli_with_shamt_32_panics() {
    execute_i_inst(F3_SLL, 1, 32);
}

#[test]
fn srli() {
    assert_eq!(execute_i_inst(F3_SRL_SRA, 0x8000_0000, 31), 1);
    assert_eq!(execute_i_inst(F3_SRL_SRA, 0xFFFF_FFFF, 4), 0x0FFF_FFFF); // filled with zeros
    assert_eq!(execute_i_inst(F3_SRL_SRA, 0x1234_5678, 0), 0x1234_5678);
}

#[test]
fn srai() {
    assert_eq!(
        execute_i_inst(F3_SRL_SRA, 0x8000_0000, SRAI_FLAG | 31),
        0xFFFF_FFFF
    );
    assert_eq!(
        execute_i_inst(F3_SRL_SRA, 0xFFFF_FFF0, SRAI_FLAG | 4),
        0xFFFF_FFFF
    ); // filled with the sign bit
    assert_eq!(
        execute_i_inst(F3_SRL_SRA, 0x7FFF_FFF0, SRAI_FLAG | 4),
        0x07FF_FFFF
    ); // positive: filled with zeros
}

/// For srli/srai, imm[11:5] must be either 0b0000000 or 0b0100000.
#[test]
#[should_panic(expected = "Unknown instruction")]
fn shift_right_with_invalid_funct7_panics() {
    execute_i_inst(F3_SRL_SRA, 0x8000_0000, 0x200 | 1); // imm[11:5] = 0b0010000
}

/// Writes to x0 are discarded.
#[test]
fn write_to_x0_is_ignored() {
    let mut cpu = Cpu::new(64);
    cpu.regs[1] = 0;
    let inst = encode_i_inst(1, 1, F3_SLT, 0, OP_IMM); // slti x0, x1, 1 (would write 1)
    cpu.mem[0..4].copy_from_slice(&inst.to_le_bytes());
    cpu.step();
    assert_eq!(cpu.regs[0], 0);
}

#[test]
fn decode_addi() {
    for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
        let inst = encode_i_inst(imm, rs1, F3_ADD_SUB, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Addi { rd, rs1, imm }));
    }
}

#[test]
fn decode_slti() {
    for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
        let inst = encode_i_inst(imm, rs1, F3_SLT, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Slti { rd, rs1, imm }));
    }
}

#[test]
fn decode_sltiu() {
    for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
        let inst = encode_i_inst(imm, rs1, F3_SLTU, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Sltiu { rd, rs1, imm }));
    }
}

#[test]
fn decode_xori() {
    for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
        let inst = encode_i_inst(imm, rs1, F3_XOR, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Xori { rd, rs1, imm }));
    }
}

#[test]
fn decode_ori() {
    for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
        let inst = encode_i_inst(imm, rs1, F3_OR, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Ori { rd, rs1, imm }));
    }
}
#[test]
fn decode_andi() {
    for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
        let inst = encode_i_inst(imm, rs1, F3_AND, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Andi { rd, rs1, imm }));
    }
}

#[test]
fn decode_slli() {
    for (shamt, rs1, rd) in [(0u32, 5, 7), (31, 31, 31)] {
        let inst = encode_i_inst(shamt as i32, rs1, F3_SLL, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Slli { rd, rs1, shamt }));
    }
}

#[test]
fn decode_srli() {
    for (shamt, rs1, rd) in [(0u32, 5, 7), (31, 31, 31)] {
        let inst = encode_i_inst(shamt as i32, rs1, F3_SRL_SRA, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Srli { rd, rs1, shamt }));
    }
}

#[test]
fn decode_srai() {
    for (shamt, rs1, rd) in [(0u32, 5, 7), (31, 31, 31)] {
        let inst = encode_i_inst(SRAI_FLAG | shamt as i32, rs1, F3_SRL_SRA, rd, OP_IMM);
        assert_eq!(decode(inst), Ok(DecodedInst::Srai { rd, rs1, shamt }));
    }
}

#[test]
fn decode_unknown_inst() {
    // Unknown opcode
    let inst = encode_i_inst(1, 2, F3_ADD_SUB, 1, 0);
    assert_eq!(decode(inst), Err(inst));

    // Invalid IMM for SLLI
    for (imm, funct3) in [(-2048, F3_SLL), (32, F3_SLL), (0x200 | 1, F3_SRL_SRA)] {
        let inst = encode_i_inst(imm, 2, funct3, 1, OP_IMM);
        assert_eq!(decode(inst), Err(inst));
    }
}
