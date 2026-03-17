
use object::{Object, ObjectSection, ObjectSymbol};

pub struct ImmArgs {
    pub imm: u16,
    pub rs1: u8,
    pub rd: u8,
    pub funct3: u8,
}

pub fn imm(raw: u32) -> ImmArgs {
    let rd = ((raw >> 7) & 0x1f) as u8;
    let funct3 = ((raw >> 12) & 0x7) as u8;
    let rs1 = ((raw >> 15) & 0x1f) as u8;
    let imm = ((raw >> 20) & 0xfff) as u16;

    ImmArgs { imm, rs1, rd, funct3 }
}

pub struct Cpu {
    pub regs: Regs,
    pub mem: [u8; 1024],
    pub code: Vec<u32>,
    pub pc: usize,
}

impl Cpu {
    pub fn new(code: Vec<u32>) -> Self {
        Self {
            regs: Regs::new(),
            mem: [0_u8; 1024],
            pc: 0,
            code,
        }
    }
    pub fn fetch(&mut self) -> Option<u32> {
        let opcode = self.code.get(self.pc);

        self.pc += 1;

        opcode.copied()
    }

    pub fn decode(&self, raw: u32) -> Instruction {
        let opcode = (raw & 0x7F) as u8;

        match opcode {
            0b0010011 => {
                let ops = imm(raw);
                
                match ops.funct3 {
                    0 => Instruction::Addi(ops.rd, ops.rs1, ops.imm),
                    _ => todo!(),
                }
            }
            0b0000011 => {
                let ops = imm(raw);

                match ops.funct3 {
                    0 => Instruction::Lb(ops.rd, ops.imm, ops.rs1),
                    _ => todo!(),
                }
            },
            0b0100011 => {
                let imm_low = (raw >> 7) & 0b11111;
                let funct3 = (raw >> 12) & 0b111;
                let rs1 = (raw >> 15) & 0b1111_1;
                let rs2 = (raw >> 20) & 0b1111_1;
                let imm_high = (raw >> 25) & 0b111_111;

                let imm = (imm_high << 5) | imm_low;

                match funct3 {
                    0 => Instruction::Sb(rs2 as u8, imm as u16, rs1 as u8),
                    _ => todo!(),
                }
            },
            0b1110011 => {
                Instruction::Ecall
            },
            _ => todo!(),
        }
    }

    pub fn execute(&mut self, ins: Instruction) {
        match ins {
            Instruction::Addi(rd, rs1, imm) => {
                let rs1 = self.regs.get(rs1);
                let rd = self.regs.get_mut(rd);

                let temp = (imm as i16) << 4;
                let msb = temp >> 15 & 1;
    
            
                let imm_signed = if msb == 0 { imm as i16 } else { temp >> 4 };
                println!("{imm_signed}");

                let val = ((rs1 as i16).wrapping_add(imm_signed)) as u16;

                *rd = (*rd & !0xFFFF) | (val & 0xFFFF) as u64;
            }
            Instruction::Sb(rs2, offset, rs1) => {
                let val = self.regs.get(rs2);
                let to_write = self.regs.get(rs1);
                
                let index = to_write as usize + offset as usize;

                if index == 0 { panic!("Invalid write!"); }

                if index <= self.mem.len() {
                    self.mem[index] = val as u8;
                }
                
            }
            Instruction::Lb(rd, offset, rs1) => {
                let to_write = self.regs.get(rs1);
                
                let index = to_write as usize + offset as usize;

                if index == 0 { panic!("Invalid read!"); }

                let rd = self.regs.get_mut(rd);


                if index <= self.mem.len() {
                    *rd = self.mem[index] as u64;
                }
            },
            Instruction::Ecall => {
                for i in self.mem.iter().skip(1) {
                    if *i == 0 { break; }
                    print!("{}", *i as char);
                }    

                println!();
            },
        }
    }

    pub fn run(&mut self) {
        loop {
            let fetch = self.fetch();
            if fetch.is_none() {
                break;
            }

            let decode = self.decode(fetch.unwrap());
            self.execute(decode);
        }
    }
}

#[derive(Debug)]
pub struct Regs {
    pub a0: u64,
    pub a1: u64,
    pub a2: u64,
    pub a3: u64,
    pub a4: u64,
    _temp: u64,
}

impl Regs {
    pub fn new() -> Self {
        Self {
            a0: 0,
            a1: 0,
            a2: 0,
            a3: 0,
            a4: 0,
            _temp: 0,
        }
    }
    pub fn get(&self, reg: u8) -> u64 {
        match reg {
            0 => 0,
            10 => self.a0,
            11 => self.a1,
            12 => self.a2,
            13 => self.a3,
            14 => self.a4,
            _ => panic!("Register not exists"),
        }
    }
    pub fn get_mut(&mut self, reg: u8) -> &mut u64 {
        match reg {
            0 => &mut self._temp,
            10 => &mut self.a0,
            11 => &mut self.a1,
            12 => &mut self.a2,
            13 => &mut self.a3,
            14 => &mut self.a4,
            _ => panic!("Register not exists"),
        }
    }
}

type Rd = u8;
type Rs1 = u8;
type Rs2 = u8;
type ImmU16 = u16;

pub enum Instruction {
    Addi(Rd, Rs1, ImmU16),
    Sb(Rs2, ImmU16, Rs1),
    Lb(Rd, ImmU16, Rs1),
    Ecall,
}

fn main() { 
    let bin = std::fs::read("main").unwrap(); 
    let file = object::File::parse(&*bin).unwrap();
    let section = file.section_by_name(".text").unwrap();
    let data = section.data().unwrap();
 
    let u32_data = data.chunks_exact(4).fold(vec![], |mut acc, val| {
        let v = u32::from_le_bytes(val.try_into().unwrap()); 
        acc.push(v);
        acc
    });

    for i in u32_data.clone() {
        //println!("{:x}", i);
    }
    
    let mut cpu = Cpu::new(u32_data);

    cpu.run();

    println!("{:?}", cpu.regs);
}
