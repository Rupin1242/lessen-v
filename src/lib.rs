const OPCODE_MASK: u32 = 0x7f;
const OPCODE_SHIFT: u32 = 0;

const RD_MASK: u32 = 0x1f;
const RD_SHIFT: u32 = 7;

const FUNCT3_MASK: u32 = 0x7;
const FUNCT3_SHIFT: u32 = 12;

const RS_MASK: u32 = 0x1f;
const RS1_SHIFT: u32 = 15;
const RS2_SHIFT: u32 = 20;

const IMM12_MASK: u32 = 0xfff;
const IMM12_SHIFT: u32 = 20;
const IMM_BITS: u32 = 12;

const IMM12_FUNCT7_MASK: u32 = 0xfe0;
const IMM12_FUNCT7_SLLI_SRLI: u32 = 0x000;
const IMM12_FUNCT7_SRAI: u32 = 0x400;
const SHAMT_MASK: u32 = 0x1f;

const FUNCT7_MASK: u32 = 0x7f;
const FUNCT7_SHIFT: u32 = 25;

const OPCODE_IMM: u32 = 0x13;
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

pub struct Cpu {
    pub regs: [u32; 32],
    pub pc: u32,
    pub mem: Vec<u8>,
}

fn sign_extend(value: u32, bits: u32) -> i32 {
    debug_assert!((1..=32).contains(&bits), "bits must be in 1..=32");

    let shift: u32 = 32 - bits;
    ((value << shift) as i32) >> shift
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecodedInst {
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
}

fn decode(instruction: u32) -> Result<DecodedInst, u32> {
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

        _ => return Err(instruction),
    };

    Ok(decoded)
}

impl Cpu {
    pub fn new(mem_size: usize) -> Self {
        Self {
            regs: [0; 32],
            pc: 0,
            mem: vec![0; mem_size],
        }
    }

    fn fetch(&self) -> u32 {
        let addr = self.pc as usize;
        u32::from_le_bytes([
            self.mem[addr],
            self.mem[addr + 1],
            self.mem[addr + 2],
            self.mem[addr + 3],
        ])
    }

    fn execute(&mut self, decoded: DecodedInst) {
        match decoded {
            DecodedInst::Addi { rd, rs1, imm } => {
                self.regs[rd] = self.regs[rs1].wrapping_add(imm as u32);
            }

            DecodedInst::Slti { rd, rs1, imm } => {
                let lhs: i32 = self.regs[rs1] as i32;
                self.regs[rd] = (lhs < imm) as u32;
            }

            DecodedInst::Sltiu { rd, rs1, imm } => {
                let lhs: u32 = self.regs[rs1];
                let rhs: u32 = imm as u32;
                self.regs[rd] = (lhs < rhs) as u32;
            }

            DecodedInst::Xori { rd, rs1, imm } => {
                self.regs[rd] = self.regs[rs1] ^ imm as u32;
            }

            DecodedInst::Ori { rd, rs1, imm } => {
                self.regs[rd] = self.regs[rs1] | imm as u32;
            }

            DecodedInst::Andi { rd, rs1, imm } => {
                self.regs[rd] = self.regs[rs1] & imm as u32;
            }

            DecodedInst::Slli { rd, rs1, shamt } => {
                self.regs[rd] = self.regs[rs1] << shamt;
            }

            DecodedInst::Srli { rd, rs1, shamt } => {
                self.regs[rd] = self.regs[rs1] >> shamt;
            }

            DecodedInst::Srai { rd, rs1, shamt } => {
                self.regs[rd] = ((self.regs[rs1] as i32) >> shamt) as u32;
            }

            DecodedInst::Add { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1].wrapping_add(self.regs[rs2]);
            }

            DecodedInst::Sub { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1].wrapping_sub(self.regs[rs2]);
            }

            DecodedInst::Sll { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1] << (self.regs[rs2] & RS_MASK);
            }

            DecodedInst::Slt { rd, rs1, rs2 } => {
                let lhs: i32 = self.regs[rs1] as i32;
                let rhs: i32 = self.regs[rs2] as i32;
                self.regs[rd] = (lhs < rhs) as u32;
            }

            DecodedInst::Sltu { rd, rs1, rs2 } => {
                let lhs = self.regs[rs1];
                let rhs = self.regs[rs2];
                self.regs[rd] = (lhs < rhs) as u32;
            }

            DecodedInst::Xor { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1] ^ self.regs[rs2];
            }

            DecodedInst::Srl { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1] >> (self.regs[rs2] & RS_MASK);
            }

            DecodedInst::Sra { rd, rs1, rs2 } => {
                self.regs[rd] = ((self.regs[rs1] as i32) >> (self.regs[rs2] & RS_MASK)) as u32;
            }

            DecodedInst::Or { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1] | self.regs[rs2];
            }

            DecodedInst::And { rd, rs1, rs2 } => {
                self.regs[rd] = self.regs[rs1] & self.regs[rs2];
            }
        }
    }

    pub fn step(&mut self) {
        let instruction = self.fetch();
        let decoded = decode(instruction)
            .unwrap_or_else(|instruction| panic!("Unknown instruction {instruction:#010x}"));

        self.execute(decoded);
        self.regs[0] = 0;
        self.pc = self.pc.wrapping_add(4);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // The opcode, funct3 and funct7 values are deliberately written as literals taken
    // from the spec instead of reusing the implementation's constants, so that a wrong
    // constant in the implementation cannot make the tests wrong in the same way.
    const OP_IMM: u32 = 0b001_0011;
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

    /// ---- sign_extend helper ----
    mod sign_extension {
        use super::*;

        #[test]
        fn twelve_bit_values() {
            assert_eq!(sign_extend(0xFFD, IMM_BITS), -3);
            assert_eq!(sign_extend(0x7FF, IMM_BITS), 2047); // largest positive value
            assert_eq!(sign_extend(0x800, IMM_BITS), -2048); // smallest negative value
        }

        #[test]
        #[should_panic(expected = "bits must be in 1..=32")]
        fn zero_bits_panics() {
            let _ = sign_extend(0x1, 0);
        }

        #[test]
        #[should_panic(expected = "bits must be in 1..=32")]
        fn too_many_bits_panics() {
            let _ = sign_extend(0x1, 33);
        }
    }

    /// ---- I-type arithmetic, logic and shift instructions ----
    ///
    /// Register-immediate operations (opcode OP-IMM). The second operand is a
    /// sign-extended 12-bit immediate; shifts use its low 5 bits as shamt.
    mod i_type_alu {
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
    }

    /// R-type arithmetic, logic and shift instructions
    ///
    /// Register-register operations (opcode OP). Both operands come from registers
    /// (rs1, rs2). funct7 tells apart instructions that share a funct3:
    /// add/sub and srl/sra.
    mod r_type_alu {
        use super::*;

        fn encode_r_inst(
            funct7: u32,
            rs2: usize,
            rs1: usize,
            funct3: u32,
            rd: usize,
            opcode: u32,
        ) -> u32 {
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
    }
}
