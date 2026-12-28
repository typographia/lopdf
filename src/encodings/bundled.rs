use std::io::Read;

include!(concat!(env!("OUT_DIR"), "/bcmap_assets.rs"));

pub(super) fn adobe_ucs2_cmap(index: usize) -> Option<Vec<u8>> {
    let &(offset, len) = ADOBE_UCS2_SLICES.get(index)?;
    let mut reader = brotli_decompressor::Decompressor::new(ADOBE_UCS2_BR, 4096);
    let mut data = Vec::new();
    reader.read_to_end(&mut data).ok()?;
    let start = offset as usize;
    let end = start.checked_add(len as usize)?;
    data.get(start..end).map(<[u8]>::to_vec)
}
