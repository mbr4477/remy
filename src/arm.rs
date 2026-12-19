use crate::memmap::{MemMap, ReadWrite};

struct Registers {
    program_counter: u32,
    stack_pointer: u32,
    r1: u32,
    r2: u32,
}

impl Registers {
    pub fn new() -> Self {
        Self {
            program_counter: 0,
            stack_pointer: 0,
            r1: 0,
            r2: 0,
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

    pub fn reset(&mut self) {
        // TODO: implement reset behavior
        self.registers.stack_pointer = self.memmap.read32(0).unwrap();
        let pc = self.memmap.read32(0x4).unwrap();
        if (pc & 0x1) != 0 {
            // Thumb-2!
        } else {
            // Bad bad bad
            panic!("Only Thumb-2 is supported");
        }
        self.registers.program_counter = pc & 0xFFFFFFFE;
        println!("SP: 0x{:08x}", self.registers.stack_pointer);
        println!("PC: 0x{:08x}", self.registers.program_counter);
    }

    pub fn run(&mut self) {
        self.reset();
    }
}
