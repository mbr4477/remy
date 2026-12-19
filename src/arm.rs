use crate::memmap::MemMap;
struct ArmCore {
    memmap: MemMap,
}

impl ArmCore {
    pub fn new(memmap: MemMap) -> Self {
        Self { memmap }
    }
}
