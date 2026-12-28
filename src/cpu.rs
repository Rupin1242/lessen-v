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

    fn read_bytes<const N: usize>(&self, addr: usize) -> Option<[u8; N]> {
        let start = addr;
        let end = start.checked_add(N)?;
        self.mem.get(start..end)?.try_into().ok()
    }

    pub fn read_u8(&self, addr: usize) -> Option<u8> {
        self.read_bytes(addr).map(u8::from_le_bytes)
    }

    pub fn read_u16(&self, addr: usize) -> Option<u16> {
        self.read_bytes(addr).map(u16::from_le_bytes)
    }

    pub fn read_u32(&self, addr: usize) -> Option<u32> {
        self.read_bytes(addr).map(u32::from_le_bytes)
    }

    fn write_bytes<const N: usize>(&mut self, addr: usize, bytes: [u8; N]) -> Option<()> {
        let start = addr;
        let end = start.checked_add(N)?;
        self.mem.get_mut(start..end)?.copy_from_slice(&bytes);
        Some(())
    }

    pub fn write_u8(&mut self, addr: usize, val: u8) -> Option<()> {
        self.write_bytes(addr, val.to_le_bytes())
    }

    pub fn write_u16(&mut self, addr: usize, val: u16) -> Option<()> {
        self.write_bytes(addr, val.to_le_bytes())
    }

    pub fn write_u32(&mut self, addr: usize, val: u32) -> Option<()> {
        self.write_bytes(addr, val.to_le_bytes())
    }

    fn fetch(&self) -> u32 {
        self.read_u32(self.pc as usize)
            .unwrap_or_else(|| panic!("instruction fetch out of bounds: pc={:#010x}", self.pc))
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

            DecodedInst::Sb { rs2, rs1, imm } => {
                let addr = self.regs[rs1].wrapping_add(imm as u32) as usize;
                self.write_u8(addr, self.regs[rs2] as u8)
                    .expect("store out of bounds");
            }

            DecodedInst::Sh { rs2, rs1, imm } => {
                let addr = self.regs[rs1].wrapping_add(imm as u32) as usize;
                self.write_u16(addr, self.regs[rs2] as u16)
                    .expect("store out of bounds");
            }

            DecodedInst::Sw { rs2, rs1, imm } => {
                let addr = self.regs[rs1].wrapping_add(imm as u32) as usize;
                self.write_u32(addr, self.regs[rs2])
                    .expect("store out of bounds");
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
