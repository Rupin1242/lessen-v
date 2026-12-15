use crate::decode::{DecodedInst, RS_MASK, decode};

pub struct Cpu {
    pub regs: [u32; 32],
    pub pc: u32,
    pub mem: Vec<u8>,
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
