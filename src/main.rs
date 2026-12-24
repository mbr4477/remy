use crate::{
    arm::ArmCore,
    loader::Loader,
    memmap::{MemMap, ReadWrite},
    storage::Storage,
};

mod arm;
mod bitwise;
mod loader;
mod memmap;
mod storage;

struct Uart {
    addr: u64,
}

impl Uart {
    pub fn new(addr: u64) -> Self {
        Self { addr }
    }

    pub fn base_addr(&self) -> u64 {
        self.addr
    }
}

impl ReadWrite for Uart {
    fn write(&mut self, addr: u64, _: memmap::AccessSize, data: u32) -> Result<(), ()> {
        if addr == self.addr {
            print!("{}", char::from_u32(data).unwrap());
        }
        Ok(())
    }

    fn read(&mut self, _: u64, _: memmap::AccessSize) -> Result<u32, ()> {
        Ok(0)
    }
}

fn main() -> Result<(), ()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 1 {
        println!("Usage: remy BIN_FILE");
        return Err(());
    }
    let bin_file_path = &args[0];

    let mut mem = MemMap::new(1 << 32);

    let code_mem = Storage::new(0, 256 * 1024);
    mem.register(0x0, 1 << 30, Box::new(code_mem)).unwrap();

    let sram_mem = Storage::new(1 << 30, 16 * 1024);
    mem.register(0x0, 1 << 30, Box::new(sram_mem)).unwrap();

    let uart = Uart::new(0x40000000);
    mem.register(uart.base_addr(), 1, Box::new(uart)).unwrap();

    Loader::load_bin(bin_file_path, &mut mem, 0x0).unwrap();

    let mut cpu = ArmCore::new(mem);
    cpu.run();

    Ok(())
}
