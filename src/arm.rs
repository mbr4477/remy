use crate::{
    bitwise::ror_c,
    memmap::{AccessSize, MemMap, ReadWrite},
};

struct Flags {
    n: bool,
    z: bool,
    c: bool,
    v: bool,
}

impl Flags {
    pub fn new() -> Self {
        Self {
            n: false,
            z: false,
            c: false,
            v: false,
        }
    }
}

struct Registers {
    program_counter: u32,
    stack_pointer: u32,
    general_purpose: [u32; 13],
}

impl Registers {
    pub fn new() -> Self {
        Self {
            program_counter: 0,
            stack_pointer: 0,
            general_purpose: [0; 13],
        }
    }
}

pub struct ArmCore {
    memmap: MemMap,
    registers: Registers,
    flags: Flags,
}

impl ArmCore {
    pub fn new(memmap: MemMap) -> Self {
        Self {
            memmap,
            registers: Registers::new(),
            flags: Flags::new(),
        }
    }

    fn reset(&mut self) {
        // TODO: implement reset behavior
        self.registers.stack_pointer = self.memmap.read(0, AccessSize::Word).unwrap();
        let pc = self.memmap.read(0x4, AccessSize::Word).unwrap();
        if (pc & 0x1) != 0 {
            // Thumb-2!
        } else {
            // Bad bad bad
            panic!("Only Thumb-2 is supported");
        }
        self.registers.program_counter = pc & 0xFFFFFFFE;
    }

    fn is_valid_register(&self, rd: u8) -> bool {
        rd < 13
    }

    fn expand_imm_with_c(&self, imm: u32) -> u32 {
        if (imm >> 10) == 0 {
            let imm8 = imm & 0xFF;
            match (imm >> 8) & 0x3 {
                0 => imm8,
                1 => (imm8 << 16) | imm8,
                2 => (imm8 << 24) | (imm8 << 8),
                3 => (imm8 << 24) | (imm8 << 16) | (imm8 << 8) | imm8,
                _ => 0,
            }
        } else {
            let val = 0x80 | (imm & 0x7F);
            ror_c(val, imm >> 7, 0)
        }
    }

    fn execute_thumb2(&mut self, instr: u32) {
        match (instr >> 12) & 0xF {
            0x2 => {
                if (instr & 0xF800) == 0x2800 {
                    // CMP <Rn>, #<imm8>
                    let n = (instr >> 8) & 0x7;
                    let imm32 = instr & 0xFF;
                    let (result, carry_out) = self.registers.general_purpose[n as usize]
                        .carrying_add(!(imm32 as u32), true);
                    self.flags.n = (result & 0x8000) != 0;
                    self.flags.z = (result & 0xFFFF) == 0;
                    self.flags.c = carry_out;
                    self.flags.v = carry_out;
                }
                self.registers.program_counter += 2;
            }
            0x4 => {
                if (instr & 0xF800) == 0x4800 {
                    // LDR (literal)
                    let t = (instr >> 8) & 0x7;
                    let imm32 = ((instr as u32) & 0xFF) << 2;
                    self.registers.general_purpose[t as usize] = self
                        .memmap
                        .read(
                            (self.registers.program_counter + 4 + imm32) as u64,
                            AccessSize::Word,
                        )
                        .unwrap();
                }
                self.registers.program_counter += 2;
            }
            0xE => {
                if (instr & 0xF800) == 0xE000 {
                    // B
                    let mut imm32 = ((instr & 0x7FF) << 1) as i32;
                    let shift = 32 - 11;
                    imm32 = (imm32 << shift) >> shift;
                    self.registers.program_counter =
                        (self.registers.program_counter + 2).wrapping_add(imm32 as u32);
                }
                self.registers.program_counter += 2;
            }
            0xd => {
                // B<c>
                let cond = (instr >> 8) & 0xF;
                let imm32 = ((instr & 0xFF) << 1) as u32;
                if (cond == 0) && self.flags.z {
                    self.registers.program_counter += 2 + imm32;
                }
                self.registers.program_counter += 2;
            }
            0x7 => {
                if (instr & 0xF800) == 0x7000 {
                    // STRB (immediate)
                    let t = (instr & 0x7) as usize;
                    let n = ((instr >> 3) & 0x7) as usize;
                    let imm32 = ((instr >> 6) & 0x1F) as u32;
                    let addr = self.registers.general_purpose[n] + imm32;
                    self.memmap
                        .write(
                            addr as u64,
                            AccessSize::Byte,
                            self.registers.general_purpose[t] & 0xFF,
                        )
                        .unwrap();
                    self.registers.program_counter += 2;
                }
            }
            0xF => {
                if (instr & 0xFDEF) == 0xF04F {
                    // MOV.W
                    let rd = ((instr >> 24) & 0xF) as u8;
                    if self.is_valid_register(rd) {
                        let imm3 = (instr >> 28) & 0x7;
                        let imm8 = (instr >> 16) & 0xFF;
                        let i = (instr >> 10) & 0x1;
                        let imm = self.expand_imm_with_c((i << 11) | (imm3 << 8) | imm8);
                        self.registers.general_purpose[rd as usize] = imm;
                    }
                    // Extract and validate the register number
                    // Decode the immediate value
                    // Check if flags should be set (and figure out how to set them)
                    self.registers.program_counter += 4;
                } else if (instr & 0xFFF0) == 0xF810 {
                    // LDRB.W
                    let base_reg = instr & 0xF;
                    let dest_reg = instr >> 28;
                    let imm8 = (instr >> 16) & 0xFF;
                    let index = (instr >> 26) & 0x1;
                    let add = (instr >> 25) & 0x1;
                    let wback = (instr >> 24) & 0x1;
                    let offset_addr = if add == 0x1 {
                        self.registers.general_purpose[base_reg as usize] + imm8
                    } else {
                        self.registers.general_purpose[base_reg as usize] - imm8
                    };
                    let addr = if index == 0x1 {
                        offset_addr
                    } else {
                        self.registers.general_purpose[base_reg as usize]
                    };
                    if wback == 0x1 {
                        self.registers.general_purpose[base_reg as usize] = offset_addr;
                    }
                    if self.is_valid_register(base_reg as u8)
                        && self.is_valid_register(dest_reg as u8)
                    {
                        self.registers.general_purpose[dest_reg as usize] =
                            self.memmap.read(addr as u64, AccessSize::Byte).unwrap();
                    }
                    self.registers.program_counter += 4;
                }
            }
            _ => {
                panic!("Unknown instruction 0x{:08x}", instr);
            }
        };
    }

    fn execute_ins(&mut self) {
        let half_word_addr = self.registers.program_counter & 0xFFFFFFFE;
        let word = self
            .memmap
            .read(half_word_addr as u64, AccessSize::Word)
            .unwrap();
        self.execute_thumb2(word);
        // Dump registers
        // println!("------------");
        // println!("SP: 0x{:08x}", self.registers.stack_pointer);
        // println!("PC: 0x{:08x}", self.registers.program_counter);
        // for i in 0..self.registers.general_purpose.len() {
        //     println!("R{i} = 0x{:08x}", self.registers.general_purpose[i]);
        // }
        // println!(
        //     "N = {}, Z = {}, C = {}, V = {}",
        //     self.flags.n, self.flags.z, self.flags.c, self.flags.v
        // );
    }

    pub fn run(&mut self) {
        self.reset();
        loop {
            self.execute_ins();
        }
    }
}
