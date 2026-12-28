const OPCODE_MASK: u32 = 0x7f;
pub(crate) const OPCODE_SHIFT: u32 = 0;

const RD_MASK: u32 = 0x1f;
pub(crate) const RD_SHIFT: u32 = 7;

const FUNCT3_MASK: u32 = 0x7;
pub(crate) const FUNCT3_SHIFT: u32 = 12;

pub(crate) const RS_MASK: u32 = 0x1f;
pub(crate) const RS1_SHIFT: u32 = 15;
pub(crate) const RS2_SHIFT: u32 = 20;

pub(crate) const IMM12_MASK: u32 = 0xfff;
pub(crate) const IMM12_SHIFT: u32 = 20;
pub(crate) const IMM_BITS: u32 = 12;

pub(crate) const IMM7_MASK: u32 = 0xfe0;
pub(crate) const IMM7_SHIFT: u32 = 20;
pub(crate) const IMM5_MASK: u32 = 0x1f;
pub(crate) const IMM5_SHIFT: u32 = 7;

const IMM12_FUNCT7_MASK: u32 = 0xfe0;
const IMM12_FUNCT7_SLLI_SRLI: u32 = 0x000;
const IMM12_FUNCT7_SRAI: u32 = 0x400;
const SHAMT_MASK: u32 = 0x1f;

const FUNCT7_MASK: u32 = 0x7f;
pub(crate) const FUNCT7_SHIFT: u32 = 25;

// const OPCODE_LOAD: u32 = 0x03;
const OPCODE_IMM: u32 = 0x13;
const OPCODE_STORE: u32 = 0x23;
const OPCODE_OP: u32 = 0x33;

const FUNCT3_ADD_SUB: u32 = 0x0;
const FUNCT3_SLL: u32 = 0x1;
const FUNCT3_SLT: u32 = 0x2;
const FUNCT3_SLTU: u32 = 0x3;
const FUNCT3_XOR: u32 = 0x4;
const FUNCT3_SRL_SRA: u32 = 0x5;
const FUNCT3_OR: u32 = 0x6;
const FUNCT3_AND: u32 = 0x7;

const FUNCT7_0X00: u32 = 0x00;
const FUNCT7_0X20: u32 = 0x20;

const FUNCT3_BYTE: u32 = 0x0;
const FUNCT3_HALF: u32 = 0x1;
const FUNCT3_WORD: u32 = 0x2;

// const FUNCT3_LB: u32 = 0x0;
// const FUNCT3_LH: u32 = 0x1;
// const FUNCT3_LW: u32 = 0x2;
// const FUNCT3_LBU: u32 = 0x3;
// const FUNCT3_LHU: u32 = 0x4;

pub(crate) fn sign_extend(value: u32, bits: u32) -> i32 {
    debug_assert!((1..=32).contains(&bits), "bits must be in 1..=32");

    let shift: u32 = 32 - bits;
    ((value << shift) as i32) >> shift
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecodedInst {
    // I-type.
    Addi { rd: usize, rs1: usize, imm: i32 },
    Slti { rd: usize, rs1: usize, imm: i32 },
    Sltiu { rd: usize, rs1: usize, imm: i32 },
    Xori { rd: usize, rs1: usize, imm: i32 },
    Ori { rd: usize, rs1: usize, imm: i32 },
    Andi { rd: usize, rs1: usize, imm: i32 },
    Slli { rd: usize, rs1: usize, shamt: u32 },
    Srli { rd: usize, rs1: usize, shamt: u32 },
    Srai { rd: usize, rs1: usize, shamt: u32 },

    // R-type.
    Add { rd: usize, rs1: usize, rs2: usize },
    Sub { rd: usize, rs1: usize, rs2: usize },
    Sll { rd: usize, rs1: usize, rs2: usize },
    Slt { rd: usize, rs1: usize, rs2: usize },
    Sltu { rd: usize, rs1: usize, rs2: usize },
    Xor { rd: usize, rs1: usize, rs2: usize },
    Srl { rd: usize, rs1: usize, rs2: usize },
    Sra { rd: usize, rs1: usize, rs2: usize },
    Or { rd: usize, rs1: usize, rs2: usize },
    And { rd: usize, rs1: usize, rs2: usize },

    Sb { rs2: usize, rs1: usize, imm: i32 },
    Sh { rs2: usize, rs1: usize, imm: i32 },
    Sw { rs2: usize, rs1: usize, imm: i32 },
}

pub(crate) fn decode(instruction: u32) -> Result<DecodedInst, u32> {
    let opcode: u32 = (instruction >> OPCODE_SHIFT) & OPCODE_MASK;
    let rd: usize = ((instruction >> RD_SHIFT) & RD_MASK) as usize;
    let funct3: u32 = (instruction >> FUNCT3_SHIFT) & FUNCT3_MASK;
    let rs1: usize = ((instruction >> RS1_SHIFT) & RS_MASK) as usize;
    let rs2: usize = ((instruction >> RS2_SHIFT) & RS_MASK) as usize;
    let funct7: u32 = (instruction >> FUNCT7_SHIFT) & FUNCT7_MASK;

    // "imm12" indicates that it is the raw value of a 12-bit field.
    let imm12: u32 = (instruction >> IMM12_SHIFT) & IMM12_MASK;
    let imm: i32 = sign_extend(imm12, IMM_BITS);
    let shamt: u32 = imm12 & SHAMT_MASK;
    let imm12_funct7: u32 = imm12 & IMM12_FUNCT7_MASK;

    let imm7: u32 = (instruction >> IMM7_SHIFT) & IMM7_MASK;
    let imm5: u32 = (instruction >> IMM5_SHIFT) & IMM5_MASK;
    let imm_s: i32 = sign_extend(imm7 | imm5, IMM_BITS);

    let decoded = match opcode {
        OPCODE_IMM => match funct3 {
            FUNCT3_ADD_SUB => DecodedInst::Addi { rd, rs1, imm },
            FUNCT3_SLT => DecodedInst::Slti { rd, rs1, imm },
            FUNCT3_SLTU => DecodedInst::Sltiu { rd, rs1, imm },
            FUNCT3_XOR => DecodedInst::Xori { rd, rs1, imm },
            FUNCT3_OR => DecodedInst::Ori { rd, rs1, imm },
            FUNCT3_AND => DecodedInst::Andi { rd, rs1, imm },
            FUNCT3_SLL if imm12_funct7 == IMM12_FUNCT7_SLLI_SRLI => {
                DecodedInst::Slli { rd, rs1, shamt }
            }
            FUNCT3_SRL_SRA if imm12_funct7 == IMM12_FUNCT7_SLLI_SRLI => {
                DecodedInst::Srli { rd, rs1, shamt }
            }
            FUNCT3_SRL_SRA if imm12_funct7 == IMM12_FUNCT7_SRAI => {
                DecodedInst::Srai { rd, rs1, shamt }
            }

            _ => return Err(instruction),
        },
        OPCODE_OP => match (funct3, funct7) {
            (FUNCT3_ADD_SUB, FUNCT7_0X00) => DecodedInst::Add { rd, rs1, rs2 },
            (FUNCT3_ADD_SUB, FUNCT7_0X20) => DecodedInst::Sub { rd, rs1, rs2 },
            (FUNCT3_SLL, FUNCT7_0X00) => DecodedInst::Sll { rd, rs1, rs2 },
            (FUNCT3_SLT, FUNCT7_0X00) => DecodedInst::Slt { rd, rs1, rs2 },
            (FUNCT3_SLTU, FUNCT7_0X00) => DecodedInst::Sltu { rd, rs1, rs2 },
            (FUNCT3_XOR, FUNCT7_0X00) => DecodedInst::Xor { rd, rs1, rs2 },
            (FUNCT3_SRL_SRA, FUNCT7_0X00) => DecodedInst::Srl { rd, rs1, rs2 },
            (FUNCT3_SRL_SRA, FUNCT7_0X20) => DecodedInst::Sra { rd, rs1, rs2 },
            (FUNCT3_OR, FUNCT7_0X00) => DecodedInst::Or { rd, rs1, rs2 },
            (FUNCT3_AND, FUNCT7_0X00) => DecodedInst::And { rd, rs1, rs2 },

            _ => return Err(instruction),
        },
        OPCODE_STORE => match funct3 {
            FUNCT3_BYTE => DecodedInst::Sb {
                rs2,
                rs1,
                imm: imm_s,
            },
            FUNCT3_HALF => DecodedInst::Sh {
                rs2,
                rs1,
                imm: imm_s,
            },
            FUNCT3_WORD => DecodedInst::Sw {
                rs2,
                rs1,
                imm: imm_s,
            },

            _ => return Err(instruction),
        },

        _ => return Err(instruction),
    };

    Ok(decoded)
}
