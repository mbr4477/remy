use crate::{
    bitwise::ror_c,
    memmap::{AccessSize, MemMap, ReadWrite},
};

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
}

impl ArmCore {
    pub fn new(memmap: MemMap) -> Self {
        Self {
            memmap,
            registers: Registers::new(),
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

    fn execute_thumb2_32(&mut self, instr: u32) {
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
            if self.is_valid_register(base_reg as u8) && self.is_valid_register(dest_reg as u8) {
                self.registers.general_purpose[dest_reg as usize] =
                    self.memmap.read(addr as u64, AccessSize::Byte).unwrap();
            }
        }
        self.registers.program_counter += 4;
    }

    fn execute_thumb2_16(&mut self, instr: u16) {
        if (instr >> 11) == 0x9 {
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

    fn execute_ins(&mut self) {
        let half_word_addr = self.registers.program_counter & 0xFFFFFFFE;
        let word = self
            .memmap
            .read(half_word_addr as u64, AccessSize::Word)
            .unwrap();
        let top_five = word & 0xF800;
        match top_five {
            0xE800 | 0xF000 | 0xF800 => self.execute_thumb2_32(word),
            _ => self.execute_thumb2_16((word & 0xFFFF) as u16),
        };

        // Dump registers
        println!("------------");
        println!("SP: 0x{:08x}", self.registers.stack_pointer);
        println!("PC: 0x{:08x}", self.registers.program_counter);
        for i in 0..self.registers.general_purpose.len() {
            println!("R{i} = 0x{:08x}", self.registers.general_purpose[i]);
        }
    }

    pub fn run(&mut self) {
        self.reset();
        self.execute_ins();
        self.execute_ins();
        self.execute_ins();
    }
}
