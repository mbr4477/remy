use std::fs;

use crate::memmap::{AccessSize, ReadWrite};

pub struct Loader;

impl Loader {
    pub fn load_bin(filename: &str, memmap: &mut dyn ReadWrite, start_addr: u64) -> Result<(), ()> {
        let contents = fs::read(filename).map_err(|_| ())?;
        let mut words = contents.len() / 4;
        if (contents.len() % 4) != 0 {
            words += 1;
        }

        for i in 0..words {
            let val: u32 = (contents[i * 4] as u32)
                | (contents[(i * 4) + 1] as u32) << 8
                | (contents[(i * 4) + 2] as u32) << 16
                | (contents[(i * 4) + 3] as u32) << 24;
            memmap
                .write(start_addr + (i * 4) as u64, AccessSize::Word, val)
                .unwrap();
        }

        Ok(())
    }
}
