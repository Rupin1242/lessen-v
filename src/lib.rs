const OPCODE_MASK: u32 = 0x7f;
const OPCODE_SHIFT: u32 = 0;

const RD_MASK: u32 = 0x1f;
const RD_SHIFT: u32 = 7;

const FUNCT3_MASK: u32 = 0x7;
const FUNCT3_SHIFT: u32 = 12;

const RS1_MASK: u32 = 0x1f;
const RS1_SHIFT: u32 = 15;

const IMM12_MASK: u32 = 0xfff;
const IMM12_SHIFT: u32 = 20;
const IMM_BITS: u32 = 12;

const OPCODE_IMM: u32 = 0x13;
const FUNCT3_ADDI: u32 = 0x0;
const FUNCT3_SLLI: u32 = 0x1;
const FUNCT3_SLTI: u32 = 0x2;
const FUNCT3_SLTIU: u32 = 0x3;
const FUNCT3_XORI: u32 = 0x4;
const FUNCT3_SRXI: u32 = 0x5; // SRLI and SRAI are the same code.
const FUNCT3_ORI: u32 = 0x6;
const FUNCT3_ANDI: u32 = 0x7;

const IMM12_FUNCT7_MASK: u32 = 0xfe0;
const IMM12_FUNCT7_SRAI: u32 = 0x400;
const SHAMT_MASK: u32 = 0x1f;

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
    Addi { rd: usize, rs1: usize, imm: i32 },
    Slti { rd: usize, rs1: usize, imm: i32 },
    Sltiu { rd: usize, rs1: usize, imm: i32 },
    Xori { rd: usize, rs1: usize, imm: i32 },
    Ori { rd: usize, rs1: usize, imm: i32 },
    Andi { rd: usize, rs1: usize, imm: i32 },
    Slli { rd: usize, rs1: usize, shamt: u32 },
    Srli { rd: usize, rs1: usize, shamt: u32 },
    Srai { rd: usize, rs1: usize, shamt: u32 },
}

fn decode(instruction: u32) -> Result<DecodedInst, u32> {
    let opcode: u32 = (instruction >> OPCODE_SHIFT) & OPCODE_MASK;
    let rd: usize = ((instruction >> RD_SHIFT) & RD_MASK) as usize;
    let funct3: u32 = (instruction >> FUNCT3_SHIFT) & FUNCT3_MASK;
    let rs1: usize = ((instruction >> RS1_SHIFT) & RS1_MASK) as usize;

    // "imm12" indicates that it is the raw value of a 12-bit field.
    let imm12: u32 = (instruction >> IMM12_SHIFT) & IMM12_MASK;
    let imm: i32 = sign_extend(imm12, IMM_BITS);
    let shamt: u32 = imm12 & SHAMT_MASK;
    let imm12_funct7: u32 = imm12 & IMM12_FUNCT7_MASK;

    let decoded = match (opcode, funct3) {
        (OPCODE_IMM, FUNCT3_ADDI) => DecodedInst::Addi { rd, rs1, imm },
        (OPCODE_IMM, FUNCT3_SLTI) => DecodedInst::Slti { rd, rs1, imm },
        (OPCODE_IMM, FUNCT3_SLTIU) => DecodedInst::Sltiu { rd, rs1, imm },
        (OPCODE_IMM, FUNCT3_XORI) => DecodedInst::Xori { rd, rs1, imm },
        (OPCODE_IMM, FUNCT3_ORI) => DecodedInst::Ori { rd, rs1, imm },
        (OPCODE_IMM, FUNCT3_ANDI) => DecodedInst::Andi { rd, rs1, imm },
        (OPCODE_IMM, FUNCT3_SLLI) if imm12_funct7 == 0 => DecodedInst::Slli { rd, rs1, shamt },
        (OPCODE_IMM, FUNCT3_SRXI) if imm12_funct7 == 0 => DecodedInst::Srli { rd, rs1, shamt },
        (OPCODE_IMM, FUNCT3_SRXI) if imm12_funct7 == IMM12_FUNCT7_SRAI => {
            DecodedInst::Srai { rd, rs1, shamt }
        }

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

    /// Encodes an I-type instruction (a tiny test-only assembler).
    fn enc_i_type(imm: i32, rs1: usize, funct3: u32, rd: usize, opcode: u32) -> u32 {
        debug_assert!((-2048..=2047).contains(&imm));

        let imm12: u32 = (imm as u32) & IMM12_MASK;
        (imm12 << IMM12_SHIFT)
            | ((rs1 as u32) << RS1_SHIFT)
            | (funct3 << FUNCT3_SHIFT)
            | ((rd as u32) << RD_SHIFT)
            | (opcode << OPCODE_SHIFT)
    }

    // ---- sign_extend helper ----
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

    // ---- I-type arithmetic, logic and shift instructions ----
    //
    // The opcode and funct3 values are deliberately written as literals taken from
    // the spec instead of reusing the implementation's constants, so that a wrong
    // constant in the implementation cannot make the tests wrong in the same way.
    mod i_type_alu {
        use super::*;

        const OP_IMM: u32 = 0x13;
        const F3_ADDI: u32 = 0b000;
        const F3_SLLI: u32 = 0b001;
        const F3_SLTI: u32 = 0b010;
        const F3_SLTIU: u32 = 0b011;
        const F3_XORI: u32 = 0b100;
        const F3_SRLI_SRAI: u32 = 0b101;
        const F3_ORI: u32 = 0b110;
        const F3_ANDI: u32 = 0b111;

        /// SRAI is distinguished from SRLI by imm[11:5] = 0b0100000.
        const SRAI_FLAG: i32 = 0x400;

        /// Executes a single `op x2, x1, imm` with x1 = rs1_val and returns x2.
        fn exec(funct3: u32, rs1_val: u32, imm: i32) -> u32 {
            let mut cpu = Cpu::new(64);
            cpu.regs[1] = rs1_val;
            let inst = enc_i_type(imm, 1, funct3, 2, OP_IMM);
            cpu.mem[0..4].copy_from_slice(&inst.to_le_bytes());
            cpu.step();
            assert_eq!(cpu.pc, 4, "pc should advance by 4");
            cpu.regs[2]
        }

        /// Checks the encoder itself against hand-assembled machine code.
        #[test]
        fn encodings_match_spec() {
            assert_eq!(enc_i_type(5, 0, F3_ADDI, 1, OP_IMM), 0x00500093); // addi  x1, x0, 5
            assert_eq!(enc_i_type(-3, 1, F3_ADDI, 2, OP_IMM), 0xFFD08113); // addi  x2, x1, -3
            assert_eq!(enc_i_type(-1, 1, F3_SLTI, 2, OP_IMM), 0xFFF0A113); // slti  x2, x1, -1
            assert_eq!(enc_i_type(-1, 1, F3_SLTIU, 2, OP_IMM), 0xFFF0B113); // sltiu x2, x1, -1
            assert_eq!(enc_i_type(-1, 1, F3_XORI, 2, OP_IMM), 0xFFF0C113); // xori  x2, x1, -1
            assert_eq!(enc_i_type(0x7FF, 1, F3_ORI, 2, OP_IMM), 0x7FF0E113); // ori   x2, x1, 2047
            assert_eq!(enc_i_type(-16, 1, F3_ANDI, 2, OP_IMM), 0xFF00F113); // andi  x2, x1, -16
            assert_eq!(enc_i_type(31, 1, F3_SLLI, 2, OP_IMM), 0x01F09113); // slli  x2, x1, 31
            assert_eq!(enc_i_type(31, 1, F3_SRLI_SRAI, 2, OP_IMM), 0x01F0D113); // srli  x2, x1, 31
            assert_eq!(
                enc_i_type(SRAI_FLAG | 31, 1, F3_SRLI_SRAI, 2, OP_IMM),
                0x41F0D113
            ); // srai  x2, x1, 31
        }

        #[test]
        fn addi() {
            assert_eq!(exec(F3_ADDI, 0, 5), 5);
            assert_eq!(exec(F3_ADDI, 5, -3), 2); // negative immediate
        }

        /// Runs two instructions in a row: the second one reads the result of the first.
        #[test]
        fn addi_sequence() {
            let mut cpu = Cpu::new(64);
            let inst1 = enc_i_type(5, 0, F3_ADDI, 1, OP_IMM); // addi x1, x0, 5
            let inst2 = enc_i_type(-3, 1, F3_ADDI, 2, OP_IMM); // addi x2, x1, -3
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
            assert_eq!(exec(F3_SLTI, 5, 10), 1);
            assert_eq!(exec(F3_SLTI, 10, 5), 0);
            assert_eq!(exec(F3_SLTI, 5, 5), 0); // equal values give 0
            assert_eq!(exec(F3_SLTI, (-1i32) as u32, 0), 1); // signed: -1 < 0
            assert_eq!(exec(F3_SLTI, 0, -1), 0); // signed: 0 < -1 is false
            assert_eq!(exec(F3_SLTI, 0x8000_0000, -2048), 1); // i32::MIN < -2048
        }

        #[test]
        fn sltiu() {
            assert_eq!(exec(F3_SLTIU, 5, 10), 1);
            assert_eq!(exec(F3_SLTIU, 10, 5), 0);
            assert_eq!(exec(F3_SLTIU, 0xFFFF_FFFF, 0), 0); // unsigned: max < 0 is false
            // The immediate is sign-extended first, then compared as unsigned: -1 -> 0xFFFF_FFFF
            assert_eq!(exec(F3_SLTIU, 0, -1), 1);
            assert_eq!(exec(F3_SLTIU, 0xFFFF_FFFE, -1), 1);
            // `sltiu rd, rs, 1` is `seqz` (1 if rs == 0)
            assert_eq!(exec(F3_SLTIU, 0, 1), 1);
            assert_eq!(exec(F3_SLTIU, 7, 1), 0);
        }

        #[test]
        fn xori() {
            assert_eq!(exec(F3_XORI, 0x0F0F_0F0F, 0x0FF), 0x0F0F_0FF0);
            assert_eq!(exec(F3_XORI, 0x1234_5678, -1), 0xEDCB_A987); // `xori -1` is `not`
        }

        #[test]
        fn ori() {
            assert_eq!(exec(F3_ORI, 0xF000_0000, 0x00F), 0xF000_000F);
            assert_eq!(exec(F3_ORI, 0, -2048), 0xFFFF_F800); // the immediate is sign-extended
        }

        #[test]
        fn andi() {
            assert_eq!(exec(F3_ANDI, 0x1234_5678, 0x0FF), 0x0000_0078);
            assert_eq!(exec(F3_ANDI, 0x1234_5678, -16), 0x1234_5670); // clears the low 4 bits
        }

        #[test]
        fn slli() {
            assert_eq!(exec(F3_SLLI, 1, 0), 1); // shamt = 0
            assert_eq!(exec(F3_SLLI, 1, 31), 0x8000_0000);
            assert_eq!(exec(F3_SLLI, 0x8000_0001, 1), 0x0000_0002); // high bits are discarded
        }

        /// SLLI requires imm[11:5] = 0b0000000.
        #[test]
        #[should_panic(expected = "Unknown instruction")]
        fn slli_with_invalid_funct7_panics() {
            exec(F3_SLLI, 1, -2048); // imm[11:5] = 0b1000000
        }

        /// On RV32I a shift amount of 32 or more (imm[5] = 1) is illegal.
        #[test]
        #[should_panic(expected = "Unknown instruction")]
        fn slli_with_shamt_32_panics() {
            exec(F3_SLLI, 1, 32);
        }

        #[test]
        fn srli() {
            assert_eq!(exec(F3_SRLI_SRAI, 0x8000_0000, 31), 1);
            assert_eq!(exec(F3_SRLI_SRAI, 0xFFFF_FFFF, 4), 0x0FFF_FFFF); // filled with zeros
            assert_eq!(exec(F3_SRLI_SRAI, 0x1234_5678, 0), 0x1234_5678);
        }

        #[test]
        fn srai() {
            assert_eq!(exec(F3_SRLI_SRAI, 0x8000_0000, SRAI_FLAG | 31), 0xFFFF_FFFF);
            assert_eq!(exec(F3_SRLI_SRAI, 0xFFFF_FFF0, SRAI_FLAG | 4), 0xFFFF_FFFF); // filled with the sign bit
            assert_eq!(exec(F3_SRLI_SRAI, 0x7FFF_FFF0, SRAI_FLAG | 4), 0x07FF_FFFF); // positive: filled with zeros
        }

        /// For srli/srai, imm[11:5] must be either 0b0000000 or 0b0100000.
        #[test]
        #[should_panic(expected = "Unknown instruction")]
        fn shift_right_with_invalid_funct7_panics() {
            exec(F3_SRLI_SRAI, 0x8000_0000, 0x200 | 1); // imm[11:5] = 0b0010000
        }

        /// Writes to x0 are discarded.
        #[test]
        fn write_to_x0_is_ignored() {
            let mut cpu = Cpu::new(64);
            cpu.regs[1] = 0;
            let inst = enc_i_type(1, 1, F3_SLTI, 0, OP_IMM); // slti x0, x1, 1 (would write 1)
            cpu.mem[0..4].copy_from_slice(&inst.to_le_bytes());
            cpu.step();
            assert_eq!(cpu.regs[0], 0);
        }

        #[test]
        fn decode_addi() {
            for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
                let inst = enc_i_type(imm, rs1, F3_ADDI, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Addi { rd, rs1, imm }));
            }
        }

        #[test]
        fn decode_slti() {
            for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
                let inst = enc_i_type(imm, rs1, F3_SLTI, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Slti { rd, rs1, imm }));
            }
        }

        #[test]
        fn decode_sltiu() {
            for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
                let inst = enc_i_type(imm, rs1, F3_SLTIU, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Sltiu { rd, rs1, imm }));
            }
        }

        #[test]
        fn decode_xori() {
            for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
                let inst = enc_i_type(imm, rs1, F3_XORI, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Xori { rd, rs1, imm }));
            }
        }

        #[test]
        fn decode_ori() {
            for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
                let inst = enc_i_type(imm, rs1, F3_ORI, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Ori { rd, rs1, imm }));
            }
        }
        #[test]
        fn decode_andi() {
            for (imm, rs1, rd) in [(3, 5, 7), (-1, 31, 31), (2047, 1, 2), (-2048, 1, 2)] {
                let inst = enc_i_type(imm, rs1, F3_ANDI, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Andi { rd, rs1, imm }));
            }
        }

        #[test]
        fn decode_slli() {
            for (shamt, rs1, rd) in [(0u32, 5, 7), (31, 31, 31)] {
                let inst = enc_i_type(shamt as i32, rs1, F3_SLLI, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Slli { rd, rs1, shamt }));
            }
        }

        #[test]
        fn decode_srli() {
            for (shamt, rs1, rd) in [(0u32, 5, 7), (31, 31, 31)] {
                let inst = enc_i_type(shamt as i32, rs1, F3_SRLI_SRAI, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Srli { rd, rs1, shamt }));
            }
        }

        #[test]
        fn decode_srai() {
            for (shamt, rs1, rd) in [(0u32, 5, 7), (31, 31, 31)] {
                let inst = enc_i_type(SRAI_FLAG | shamt as i32, rs1, F3_SRLI_SRAI, rd, OP_IMM);
                assert_eq!(decode(inst), Ok(DecodedInst::Srai { rd, rs1, shamt }));
            }
        }

        #[test]
        fn decode_unknown_inst() {
            // Unknown opcode
            let inst = enc_i_type(1, 2, F3_ADDI, 1, 0);
            assert_eq!(decode(inst), Err(inst));

            // Invalid IMM for SLLI
            for (imm, funct3) in [(-2048, F3_SLLI), (32, F3_SLLI), (0x200 | 1, F3_SRLI_SRAI)] {
                let inst = enc_i_type(imm, 2, funct3, 1, OP_IMM);
                assert_eq!(decode(inst), Err(inst));
            }
        }
    }
}
