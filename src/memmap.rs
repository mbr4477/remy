pub enum AccessSize {
    Byte,
    HalfWord,
    Word,
}

pub trait ReadWrite {
    fn write(&mut self, addr: u64, access_size: AccessSize, data: u32) -> Result<(), ()>;
    fn read(&mut self, addr: u64, access_size: AccessSize) -> Result<u32, ()>;
}

#[derive(Debug, PartialEq)]
pub enum RegisterError {
    OverlapsExistingRegion,
    OutOfRange,
}

struct RegionEntry {
    start_addr: u64,
    size: u64,
    region: Box<dyn ReadWrite>,
}

pub struct MemMap {
    size: u64,
    regions: Vec<RegionEntry>,
}

impl MemMap {
    pub fn new(size: u64) -> Self {
        Self {
            size,
            regions: vec![],
        }
    }

    pub fn register(
        &mut self,
        start_addr: u64,
        size: u64,
        region: Box<dyn ReadWrite>,
    ) -> Result<(), RegisterError> {
        if (start_addr + size) > self.size {
            return Err(RegisterError::OutOfRange);
        }

        if self.regions.is_empty() {
            self.regions.push(RegionEntry {
                start_addr,
                size,
                region,
            });
        } else {
            let mut index_idx = self.regions.len();

            for i in 0..self.regions.len() {
                if start_addr < self.regions[i].start_addr {
                    if ((start_addr + size) > self.regions[i].start_addr)
                        || ((i > 0)
                            && ((self.regions[i - 1].start_addr + self.regions[i - 1].size)
                                > start_addr))
                    {
                        return Err(RegisterError::OverlapsExistingRegion);
                    }

                    index_idx = i;

                    break;
                }
            }

            self.regions.insert(
                index_idx,
                RegionEntry {
                    start_addr,
                    size,
                    region,
                },
            );
        }

        Ok(())
    }
}

impl ReadWrite for MemMap {
    fn write(&mut self, addr: u64, access_size: AccessSize, value: u32) -> Result<(), ()> {
        for entry in &mut self.regions {
            if (addr >= entry.start_addr) && (addr < (entry.start_addr + entry.size)) {
                return entry.region.write(addr, access_size, value);
            }
        }
        Ok(())
    }

    fn read(&mut self, addr: u64, access_size: AccessSize) -> Result<u32, ()> {
        for entry in &mut self.regions {
            if (addr >= entry.start_addr) && (addr < (entry.start_addr + entry.size)) {
                return entry.region.read(addr, access_size);
            }
        }
        Err(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    struct FakeRegion;

    impl ReadWrite for FakeRegion {
        fn read(&mut self, addr: u64, access_size: AccessSize) -> Result<u32, ()> {
            Err(())
        }

        fn write(&mut self, addr: u64, access_size: AccessSize, value: u32) -> Result<(), ()> {
            Err(())
        }
    }

    #[test]
    fn register_region_after_existing_regions_is_ok() {
        let mut uut = MemMap::new(1024);
        let region1 = FakeRegion {};
        let region2 = FakeRegion {};
        let region1_res = uut.register(0, 512, Box::new(region1));
        assert!(region1_res.is_ok());
        let region2_res = uut.register(512, 512, Box::new(region2));
        assert!(region2_res.is_ok());
    }

    #[test]
    fn register_region_before_existing_regions_is_ok() {
        let mut uut = MemMap::new(1024);
        let region1 = FakeRegion {};
        let region2 = FakeRegion {};
        let region1_res = uut.register(512, 512, Box::new(region1));
        assert!(region1_res.is_ok());
        let region2_res = uut.register(0, 512, Box::new(region2));
        assert!(region2_res.is_ok());
    }

    #[test]
    fn register_region_between_existing_regions_is_ok() {
        let mut uut = MemMap::new(1024);
        let region1 = FakeRegion {};
        let region2 = FakeRegion {};
        let region3 = FakeRegion {};
        let region1_res = uut.register(0, 512, Box::new(region1));
        assert!(region1_res.is_ok());
        let region2_res = uut.register(768, 256, Box::new(region2));
        assert!(region2_res.is_ok());
        let region3_res = uut.register(512, 256, Box::new(region3));
        assert!(region3_res.is_ok());
    }

    #[test]
    fn register_starting_outside_size_returns_out_of_range() {
        let mut uut = MemMap::new(1024);
        let fake_region = FakeRegion {};
        let result = uut.register(1024, 1, Box::new(fake_region));
        assert!(result.expect_err("Expected Err") == RegisterError::OutOfRange);
    }

    #[test]
    fn register_extending_outside_size_returns_out_of_range() {
        let mut uut = MemMap::new(1024);
        let fake_region = FakeRegion {};
        let result = uut.register(1023, 2, Box::new(fake_region));
        assert!(result.expect_err("Expected Err") == RegisterError::OutOfRange);
    }

    #[test]
    fn register_overlapping_next_region_returns_overlap_error() {
        let mut uut = MemMap::new(1024);
        let region1 = FakeRegion {};
        let region2 = FakeRegion {};
        let region1_res = uut.register(512, 512, Box::new(region1));
        assert!(region1_res.is_ok());
        let region2_res = uut.register(511, 2, Box::new(region2));
        assert!(region2_res.expect_err("Expected Err") == RegisterError::OverlapsExistingRegion);
    }
}
