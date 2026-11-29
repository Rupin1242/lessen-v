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

const OPCODE_ADDI: u32 = 0x13;
const FUNCT3_ADDI: u32 = 0x0;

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

    pub fn step(&mut self) {
        let instruction = self.fetch();

        let opcode: u32 = (instruction >> OPCODE_SHIFT) & OPCODE_MASK;
        let rd: usize = ((instruction >> RD_SHIFT) & RD_MASK) as usize;
        let funct3: u32 = (instruction >> FUNCT3_SHIFT) & FUNCT3_MASK;
        let rs1: usize = ((instruction >> RS1_SHIFT) & RS1_MASK) as usize;

        // “imm12” indicates that it is the raw value of a 12-bit field.
        let imm12: u32 = (instruction >> IMM12_SHIFT) & IMM12_MASK;
        let imm: i32 = sign_extend(imm12, IMM_BITS);

        match (opcode, funct3) {
            (OPCODE_ADDI, FUNCT3_ADDI) => {
                self.regs[rd] = self.regs[rs1].wrapping_add(imm as u32);
            }

            _ => panic!("Unknown instruction {instruction:#010x}"),
        }

        self.regs[0] = 0;
        self.pc += 4;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn enc_i_type(imm: i32, rs1: usize, funct3: u32, rd: usize, opcode: u32) -> u32 {
        debug_assert!((-2048..=2047).contains(&imm));

        let imm12: u32 = (imm as u32) & IMM12_MASK;
        (imm12 << IMM12_SHIFT)
            | ((rs1 as u32) << RS1_SHIFT)
            | (funct3 << FUNCT3_SHIFT)
            | ((rd as u32) << RD_SHIFT)
            | (opcode << OPCODE_SHIFT)
    }

    #[test]
    fn test_addi_pos_neg() {
        let mut cpu = Cpu::new(1024);

        let inst1 = enc_i_type(5, 0, FUNCT3_ADDI, 1, OPCODE_ADDI);
        let inst2 = enc_i_type(-3, 1, FUNCT3_ADDI, 2, OPCODE_ADDI);

        assert_eq!(inst1, 0x00500093);
        assert_eq!(inst2, 0xFFD08113);

        cpu.mem[0..4].copy_from_slice(&inst1.to_le_bytes());
        cpu.mem[4..8].copy_from_slice(&inst2.to_le_bytes());

        cpu.step();
        cpu.step();

        assert_eq!(cpu.regs[1], 5);
        assert_eq!(cpu.regs[2], 2);
        assert_eq!(cpu.pc, 8);
    }

    #[test]
    fn test_sign_extend() {
        assert_eq!(sign_extend(0xFFD, IMM_BITS), -3);
        assert_eq!(sign_extend(0x7FF, IMM_BITS), 2047);
        assert_eq!(sign_extend(0x800, IMM_BITS), -2048);
    }

    #[test]
    #[should_panic(expected = "bits must be in 1..=32")]
    fn test_sign_extend_bits_zero_panics() {
        let _ = sign_extend(0x1, 0);
    }

    #[test]
    #[should_panic(expected = "bits must be in 1..=32")]
    fn test_sign_extend_bits_too_large_panics() {
        let _ = sign_extend(0x1, 33);
    }
}
