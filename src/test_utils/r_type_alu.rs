//! R-type arithmetic, logic and shift instructions
//!
//! Register-register operations (opcode OP). Both operands come from registers
//! (rs1, rs2). funct7 tells apart instructions that share a funct3:
//! add/sub and srl/sra.

use super::*;

fn encode_r_inst(funct7: u32, rs2: usize, rs1: usize, funct3: u32, rd: usize, opcode: u32) -> u32 {
    debug_assert!(funct7 <= 0b0111_1111);
    debug_assert!(funct3 <= 0b111);

    (funct7 << FUNCT7_SHIFT)
        | ((rs2 as u32) << RS2_SHIFT)
        | ((rs1 as u32) << RS1_SHIFT)
        | (funct3 << FUNCT3_SHIFT)
        | ((rd as u32) << RD_SHIFT)
        | (opcode << OPCODE_SHIFT)
}

/// Executes a single 'op x3, x1, x2', with x1 = rs1_val, x2 = rs2_val and returns x3.
fn execute_r_inst(funct7: u32, rs1_val: u32, rs2_val: u32, funct3: u32) -> u32 {
    let mut cpu = Cpu::new(64);
    cpu.regs[1] = rs1_val;
    cpu.regs[2] = rs2_val;
    let inst = encode_r_inst(funct7, 2, 1, funct3, 3, OP_OP);
    cpu.mem[0..4].copy_from_slice(&inst.to_le_bytes());
    cpu.step();
    assert_eq!(cpu.pc, 4, "pc should advance by 4");
    cpu.regs[3]
}

type MakeRInst = fn(usize, usize, usize) -> DecodedInst; // rs2, rs1, rd

#[test]
#[rustfmt::skip]
fn encodings_match_spec() {
    assert_eq!(encode_r_inst(F7_0X00, 3, 2, F3_ADD_SUB, 1, OP_OP), 0x0031_00B3); // add  x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X20, 3, 2, F3_ADD_SUB, 1, OP_OP), 0x4031_00B3); // sub  x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X00, 3, 2, F3_SLL, 1, OP_OP), 0x0031_10B3); // sll  x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X00, 3, 2, F3_SLT, 1, OP_OP), 0x0031_20B3); // slt  x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X00, 3, 2, F3_SLTU, 1, OP_OP), 0x0031_30B3); // sltu x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X00, 3, 2, F3_XOR, 1, OP_OP), 0x0031_40B3); // xor  x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X00, 3, 2, F3_SRL_SRA, 1, OP_OP), 0x0031_50B3); // srl  x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X20, 3, 2, F3_SRL_SRA, 1, OP_OP), 0x4031_50B3); // sra  x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X00, 3, 2, F3_OR, 1, OP_OP), 0x0031_60B3); // or   x1, x2, x3
    assert_eq!(encode_r_inst(F7_0X00, 3, 2, F3_AND, 1, OP_OP), 0x0031_70B3); // and  x1, x2, x3
}

#[test]
fn add() {
    assert_eq!(execute_r_inst(F7_0X00, 1, 2, F3_ADD_SUB), 3);
    assert_eq!(
        execute_r_inst(F7_0X00, 0xFFFF_FFFF, 0xFFFF_FFFE, F3_ADD_SUB),
        0xFFFF_FFFD
    );
}

#[test]
fn sub() {
    assert_eq!(execute_r_inst(F7_0X20, 2, 1, F3_ADD_SUB), 1);
    assert_eq!(execute_r_inst(F7_0X20, 1, 2, F3_ADD_SUB), 0xFFFF_FFFF);
}

#[test]
fn sll() {
    assert_eq!(execute_r_inst(F7_0X00, 1, 0, F3_SLL), 1);
    assert_eq!(execute_r_inst(F7_0X00, 1, 31, F3_SLL), 0x8000_0000);
    assert_eq!(execute_r_inst(F7_0X00, 1, 32, F3_SLL), 1);
    assert_eq!(execute_r_inst(F7_0X00, 2, 31, F3_SLL), 0);
}

#[test]
fn slt() {
    assert_eq!(execute_r_inst(F7_0X00, 1, 0, F3_SLT), 0);
    assert_eq!(execute_r_inst(F7_0X00, 0, 1, F3_SLT), 1);
    assert_eq!(execute_r_inst(F7_0X00, 1, 1, F3_SLT), 0); // equal values give 0.
    assert_eq!(execute_r_inst(F7_0X00, 0xFFFF_FFFF, 0xFFFF_FFFE, F3_SLT), 0); // -1 < -2 is false.
    assert_eq!(execute_r_inst(F7_0X00, 0, 0xFFFF_FFFF, F3_SLT), 0); // 0 < -1 is false.
    assert_eq!(execute_r_inst(F7_0X00, 0xFFFF_FFFF, 1, F3_SLT), 1); // -1 < 1 is true.
}

#[test]
fn sltu() {
    assert_eq!(execute_r_inst(F7_0X00, 1, 0, F3_SLTU), 0);
    assert_eq!(execute_r_inst(F7_0X00, 0, 1, F3_SLTU), 1);
    assert_eq!(execute_r_inst(F7_0X00, 1, 1, F3_SLTU), 0); // equal values give 0.
    assert_eq!(
        execute_r_inst(F7_0X00, 0xFFFF_FFFF, 0xFFFF_FFFE, F3_SLTU), // 4,294,967,295 < 4,294,967,294 is false.
        0
    );
    assert_eq!(execute_r_inst(F7_0X00, 0, 0xFFFF_FFFF, F3_SLTU), 1); // 0 < 4,294,967,295 is true.
}

#[test]
fn xor() {
    assert_eq!(
        execute_r_inst(F7_0X00, 0xF0F0_F0F0, 0x0F0F_0F0F, F3_XOR),
        0xFFFF_FFFF
    );
    assert_eq!(
        execute_r_inst(F7_0X00, 0xF0F0_F0F0, 0xFFFF_FFFF, F3_XOR),
        0x0F0F_0F0F
    );
    assert_eq!(execute_r_inst(F7_0X00, 0b1100, 0b1010, F3_XOR), 0b0110);
}

#[test]
fn srl() {
    assert_eq!(
        execute_r_inst(F7_0X00, 0x8000_0000, 1, F3_SRL_SRA),
        0x4000_0000
    );
    assert_eq!(execute_r_inst(F7_0X00, 0x8000_0000, 31, F3_SRL_SRA), 1);
    assert_eq!(execute_r_inst(F7_0X00, 0, 1, F3_SRL_SRA), 0);
    assert_eq!(execute_r_inst(F7_0X00, 1234, 0, F3_SRL_SRA), 1234);
    assert_eq!(execute_r_inst(F7_0X00, 1, 32, F3_SRL_SRA), 1);
}

#[test]
fn sra() {
    assert_eq!(
        execute_r_inst(F7_0X20, 0x8000_0000, 1, F3_SRL_SRA),
        0xC000_0000
    );
    assert_eq!(
        execute_r_inst(F7_0X20, 0x8000_0000, 31, F3_SRL_SRA),
        0xFFFF_FFFF
    );
    assert_eq!(execute_r_inst(F7_0X20, 1, 1, F3_SRL_SRA), 0);
    assert_eq!(execute_r_inst(F7_0X20, 1234, 0, F3_SRL_SRA), 1234);
    assert_eq!(execute_r_inst(F7_0X20, 1, 32, F3_SRL_SRA), 1);
}

#[test]
fn or() {
    assert_eq!(
        execute_r_inst(F7_0X00, 0xF000_0000, 0x0F, F3_OR),
        0xF000_000F
    );
    assert_eq!(execute_r_inst(F7_0X00, 0, 0, F3_OR), 0);
    assert_eq!(execute_r_inst(F7_0X00, 1, 1, F3_OR), 1);
    assert_eq!(execute_r_inst(F7_0X00, 0b1100, 0b1010, F3_OR), 0b1110);
}

#[test]
fn and() {
    assert_eq!(execute_r_inst(F7_0X00, 0xF000_0000, 0x0F, F3_AND), 0);
    assert_eq!(execute_r_inst(F7_0X00, 0, 0, F3_AND), 0);
    assert_eq!(execute_r_inst(F7_0X00, 1, 1, F3_AND), 1);
    assert_eq!(execute_r_inst(F7_0X00, 0b1100, 0b1010, F3_AND), 0b1000);
}

#[test]
fn add_sequence() {
    let mut cpu = Cpu::new(64);
    let inst1 = encode_r_inst(F7_0X00, 3, 2, F3_ADD_SUB, 1, OP_OP);
    let inst2 = encode_r_inst(F7_0X00, 1, 3, F3_ADD_SUB, 2, OP_OP);
    cpu.mem[0..4].copy_from_slice(&inst1.to_le_bytes());
    cpu.mem[4..8].copy_from_slice(&inst2.to_le_bytes());
    cpu.regs[1] = 1;
    cpu.regs[2] = 2;
    cpu.regs[3] = 3;

    cpu.step();
    cpu.step();

    assert_eq!(cpu.regs[1], 5);
    assert_eq!(cpu.regs[2], 8);
    assert_eq!(cpu.pc, 8);
}

#[test]
fn decode_r_inst() {
    #[rustfmt::skip]
    let cases: [(&str, u32, u32, MakeRInst); 10] = [
        ("add", F7_0X00, F3_ADD_SUB, |rs2, rs1, rd| DecodedInst::Add { rd, rs1, rs2 }),
        ("sub", F7_0X20, F3_ADD_SUB, |rs2, rs1, rd| DecodedInst::Sub { rd, rs1, rs2 }),
        ("sll", F7_0X00, F3_SLL, |rs2, rs1, rd| DecodedInst::Sll { rd, rs1, rs2 }),
        ("slt", F7_0X00, F3_SLT, |rs2, rs1, rd| DecodedInst::Slt { rd, rs1, rs2 }),
        ("sltu", F7_0X00, F3_SLTU, |rs2, rs1, rd| DecodedInst::Sltu { rd, rs1, rs2 }),
        ("xor", F7_0X00, F3_XOR, |rs2, rs1, rd| DecodedInst::Xor { rd, rs1, rs2 }),
        ("srl", F7_0X00, F3_SRL_SRA, |rs2, rs1, rd| DecodedInst::Srl { rd, rs1, rs2 }),
        ("sra", F7_0X20, F3_SRL_SRA, |rs2, rs1, rd| DecodedInst::Sra { rd, rs1, rs2 }),
        ("or", F7_0X00, F3_OR, |rs2, rs1, rd| DecodedInst::Or { rd, rs1, rs2 }),
        ("and", F7_0X00, F3_AND, |rs2, rs1, rd| DecodedInst::And { rd, rs1, rs2 }),
    ];

    for (name, funct7, funct3, make_r_inst) in cases {
        for (rs2, rs1, rd) in [(1, 2, 3), (3, 2, 1), (0, 0, 0), (31, 31, 31)] {
            let inst = encode_r_inst(funct7, rs2, rs1, funct3, rd, OP_OP);
            assert_eq!(
                decode(inst),
                Ok(make_r_inst(rs2, rs1, rd)),
                "{name}, rd:{rd}, rs1:{rs1}, rs2:{rs2}"
            );
        }
    }
}

#[test]
fn decode_unknown_r_inst() {
    // Unknown funct7.
    let inst = encode_r_inst(2, 3, 2, F3_ADD_SUB, 1, OP_OP);
    assert_eq!(decode(inst), Err(inst));

    // Invalid combination of 'funct7' and 'funct3'.
    let inst = encode_r_inst(F7_0X20, 3, 2, F3_SLL, 1, OP_OP);
    assert_eq!(decode(inst), Err(inst));
}
