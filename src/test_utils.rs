use crate::cpu::Cpu;
use crate::decode::*;

mod i_type_alu;
mod l_type_alu;
mod memory_access_helper;
mod r_type_alu;
mod s_type_alu;
mod sign_extensions;

// The opcode, funct3 and funct7 values are deliberately written as literals taken
// from the spec instead of reusing the implementation's constants, so that a wrong
// constant in the implementation cannot make the tests wrong in the same way.
// const OP_LOAD: u32 = 0b000_0011;
const OP_IMM: u32 = 0b001_0011;
const OP_STORE: u32 = 0b010_0011;
const OP_OP: u32 = 0b011_0011;

const F7_0X00: u32 = 0b000_0000;
const F7_0X20: u32 = 0b010_0000;

const F3_ADD_SUB: u32 = 0b000;
const F3_SLL: u32 = 0b001;
const F3_SLT: u32 = 0b010;
const F3_SLTU: u32 = 0b011;
const F3_XOR: u32 = 0b100;
const F3_SRL_SRA: u32 = 0b101;
const F3_OR: u32 = 0b110;
const F3_AND: u32 = 0b111;

const F3_SB: u32 = 0b000;
const F3_SH: u32 = 0b001;
const F3_SW: u32 = 0b010;
