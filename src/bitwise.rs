pub fn ror_c(val: u32, shift: u32, carry: u32) -> u32 {
    let mod_shift = shift % 32;
    ((carry & 0x1) << (32 - mod_shift)) | (val >> shift) | (val << (32 - shift))
}
