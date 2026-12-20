use crate::memmap::{AccessSize, ReadWrite};

pub struct Storage {
    start_addr: u64,
    data: Vec<u8>,
}

impl Storage {
    pub fn new(start_addr: u64, size_bytes: usize) -> Self {
        Self {
            start_addr,
            data: vec![0; size_bytes],
        }
    }
}

impl ReadWrite for Storage {
    fn read(&mut self, addr: u64, access_size: AccessSize) -> Result<u32, ()> {
        match access_size {
            AccessSize::Byte => Ok(self.data[(addr - self.start_addr) as usize] as u32),
            AccessSize::HalfWord => Ok((self.data[(addr - self.start_addr) as usize] as u32)
                | ((self.data[(addr - self.start_addr + 1) as usize] as u32) << 8)),
            AccessSize::Word => Ok(self.data[(addr - self.start_addr) as usize] as u32
                | ((self.data[(addr - self.start_addr + 1) as usize] as u32) << 8)
                | ((self.data[(addr - self.start_addr + 2) as usize] as u32) << 16)
                | ((self.data[(addr - self.start_addr + 3) as usize] as u32) << 24)),
        }
    }

    fn write(&mut self, addr: u64, access_size: AccessSize, value: u32) -> Result<(), ()> {
        match access_size {
            AccessSize::Byte => {
                self.data[(addr - self.start_addr) as usize] = value as u8;
            }
            AccessSize::HalfWord => {
                self.data[(addr - self.start_addr) as usize] = (value & 0xFF) as u8;
                self.data[(addr - self.start_addr + 1) as usize] = ((value >> 8) & 0xFF) as u8;
            }
            AccessSize::Word => {
                self.data[(addr - self.start_addr) as usize] = (value & 0xFF) as u8;
                self.data[(addr - self.start_addr + 1) as usize] = ((value >> 8) & 0xFF) as u8;
                self.data[(addr - self.start_addr + 2) as usize] = ((value >> 16) & 0xFF) as u8;
                self.data[(addr - self.start_addr + 3) as usize] = ((value >> 24) & 0xFF) as u8;
            }
        };
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn read_returns_error_if_addr_out_of_range() {
        let mut uut = Storage::new(128, 256);
        let result = uut.read(0, AccessSize::Byte);
        assert!(result.is_err());
    }

    #[test]
    fn write_returns_error_if_addr_out_of_range() {
        let mut uut = Storage::new(128, 256);
        let result = uut.write(0, AccessSize::Byte, 0);
        assert!(result.is_err());
    }

    #[test]
    fn write_read_cycle_returns_written_value() {
        let mut uut = Storage::new(128, 256);
        let write_result = uut.write(132, AccessSize::Byte, 42);
        assert!(write_result.is_ok());
        let read_result = uut.read(132, AccessSize::Byte);
        assert!(read_result.expect("Expected Ok") == 42);
    }
}
