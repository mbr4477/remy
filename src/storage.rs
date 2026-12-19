use crate::memmap::ReadWrite;

pub struct Storage {
    start_addr: u64,
    data_words: Vec<u32>,
}

impl Storage {
    pub fn new(start_addr: u64, size_bytes: usize) -> Self {
        Self {
            start_addr,
            data_words: vec![0; size_bytes / 4],
        }
    }

    fn is_valid(&self, addr: u64) -> bool {
        return ((addr % 4) == 0)
            && (addr >= self.start_addr)
            && (addr < (self.start_addr + (self.data_words.len() * 4) as u64));
    }
}

impl ReadWrite for Storage {
    fn read32(&mut self, addr: u64) -> Result<u32, ()> {
        if !self.is_valid(addr) {
            return Err(());
        }
        Ok(self.data_words[(addr - self.start_addr) as usize / 4])
    }

    fn write32(&mut self, addr: u64, value: u32) -> Result<(), ()> {
        if !self.is_valid(addr) {
            return Err(());
        }
        self.data_words[(addr - self.start_addr) as usize / 4] = value;
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn read32_returns_error_if_addr_not_aligned() {
        let mut uut = Storage::new(128, 256);
        let result = uut.read32(129);
        assert!(result.is_err());
    }

    #[test]
    fn write32_returns_error_if_addr_not_aligned() {
        let mut uut = Storage::new(128, 256);
        let result = uut.write32(129, 0);
        assert!(result.is_err());
    }

    #[test]
    fn read32_returns_error_if_addr_out_of_range() {
        let mut uut = Storage::new(128, 256);
        let result = uut.read32(0);
        assert!(result.is_err());
    }

    #[test]
    fn write32_returns_error_if_addr_out_of_range() {
        let mut uut = Storage::new(128, 256);
        let result = uut.write32(0, 0);
        assert!(result.is_err());
    }

    #[test]
    fn write_read_cycle_returns_written_value() {
        let mut uut = Storage::new(128, 256);
        let write_result = uut.write32(132, 42);
        assert!(write_result.is_ok());
        let read_result = uut.read32(132);
        assert!(read_result.expect("Expected Ok") == 42);
    }
}
