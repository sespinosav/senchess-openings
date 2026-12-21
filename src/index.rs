//! The offline compiler emits sorted 40-byte directory entries.
//! All reads are bounds-checked and independent of host alignment and byte order.
pub(crate) fn u16le(b: &[u8]) -> usize {
    u16::from_le_bytes(b[..2].try_into().unwrap()) as usize
}
pub(crate) fn u32le(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}
#[cfg(any(feature = "theory", feature = "statistics"))]
pub(crate) fn text(b: &'static [u8]) -> &'static str {
    let n = b.iter().position(|x| *x == 0).unwrap_or(b.len());
    std::str::from_utf8(&b[..n]).unwrap()
}
pub(crate) fn rows(
    key: &[u8; 34],
    directory: &[u8],
    data: &'static [u8],
    size: usize,
) -> std::slice::ChunksExact<'static, u8> {
    let mut lo = 0;
    let mut hi = directory.len() / 40;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let entry = &directory[mid * 40..][..40];
        match entry[..34].cmp(key) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => {
                let start = u32le(&entry[36..]) as usize * size;
                let count = u16le(&entry[34..]);
                return data[start..][..count * size].chunks_exact(size);
            }
        }
    }
    [].chunks_exact(size)
}
