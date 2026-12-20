use crate::{arm::ArmCore, loader::Loader, memmap::MemMap, storage::Storage};

mod arm;
mod bitwise;
mod loader;
mod memmap;
mod storage;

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

    Loader::load_bin(bin_file_path, &mut mem, 0x0).unwrap();

    let mut cpu = ArmCore::new(mem);
    cpu.run();

    Ok(())
}
