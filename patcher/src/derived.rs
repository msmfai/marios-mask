//! Deterministic, bounded source expansion and ROM packing; all asset bytes come from user ROMs.
//!
//! Every Mario's Mask ROM carries the Super Mario 64 world, so it ships compressed. A recipe
//! rebuilds the uncompressed image from three dictionaries (Majora's Mask, an expanded Super Mario
//! 64, and the Ocarina of Time files every NTSC revision shares); `pack` then compresses it into
//! the cartridge layout. Packing lays segments out in DMA order, so an image whose segment sizes
//! match the shipping build packs to the shipping ROM byte for byte, and one changed by a build
//! option (Mario's colours, game mode) still packs to a valid ROM.
use anyhow::{ensure, Context, Result};

mod oot_common {
    include!("oot_common.rs");
}

/// The cartridge layout of one shipping ROM, generated from its build.
pub struct Plan {
    pub output_size: usize,
    pub dma_start: usize,
    /// (vrom start, vrom end, rom start, rom end); rom end 0 = stored uncompressed,
    /// rom start 0xffffffff = absent.
    pub entries: &'static [(usize, usize, usize, usize)],
}

pub fn sm64_source(rom: &[u8], world_scale: f64) -> Result<Vec<u8>> {
    let mut source = rom.to_vec();
    append_scaled_vertices(&mut source, rom, world_scale);
    for offset in (0..rom.len().saturating_sub(16)).step_by(4) {
        if &rom[offset..offset + 4] == b"MIO0" {
            let size = u32::from_be_bytes(rom[offset + 4..offset + 8].try_into()?) as usize;
            ensure!(size <= 8 * 1024 * 1024, "Implausible SM64 compressed asset");
            let decoded = crunch64::mio0::decompress(&rom[offset..])
                .map_err(|e| anyhow::anyhow!("SM64 MIO0 at {offset:x}: {e}"))?;
            source.extend_from_slice(&decoded);
            append_scaled_vertices(&mut source, &decoded, world_scale);
            ensure!(
                source.len() <= 128 * 1024 * 1024,
                "SM64 source expansion exceeded budget"
            );
        }
    }
    Ok(source)
}

fn append_scaled_vertices(source: &mut Vec<u8>, bytes: &[u8], world_scale: f64) {
    // The importer converts 16-byte N64 Vtx coordinates from SM64 units to MM units. Arrays are
    // 8-byte aligned, so expose both legal alignments. Flags must be zero; UV/colour/normal
    // bytes remain exactly as supplied by the ROM.
    for alignment in [0, 8] {
        let mut scaled = bytes.to_vec();
        if alignment >= scaled.len() {
            continue;
        }
        for vertex in scaled[alignment..].chunks_exact_mut(16) {
            if vertex[6..8] != [0, 0] {
                continue;
            }
            for axis in [0, 2, 4] {
                let value = i16::from_be_bytes([vertex[axis], vertex[axis + 1]]);
                let mapped = (f64::from(value) / world_scale).round() as i16;
                vertex[axis..axis + 2].copy_from_slice(&mapped.to_be_bytes());
            }
        }
        source.extend_from_slice(&scaled);
    }
}

/// The Ocarina of Time dictionary: the Talon object, then every decompressed file that is
/// identical in all supported NTSC revisions (1.0, 1.1, 1.2), in a fixed order, found in the
/// player's ROM by SHA-1. Any revision therefore yields the same bytes.
pub fn oot_source(rom: &[u8]) -> Result<Vec<u8>> {
    use sha1::{Digest, Sha1};
    use std::collections::HashMap;
    let mut source = crate::oot::stone_talon_source(rom)?;
    const FIRST: [u8; 20] = [
        0, 0, 0, 0, 0, 0, 0x10, 0x60, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10, 0x60,
    ];
    let start = rom
        .windows(FIRST.len())
        .position(|w| w == FIRST)
        .context("Ocarina of Time DMA table not found")?;
    let mut by_hash: HashMap<[u8; 20], Vec<u8>> = HashMap::new();
    let mut total = 0usize;
    for index in 0..2048 {
        let offset = start + index * 16;
        let e = rom
            .get(offset..offset + 16)
            .context("OoT DMA table truncated")?;
        let read = |i| u32::from_be_bytes(e[i..i + 4].try_into().unwrap()) as usize;
        let (vs, ve, ps, pe) = (read(0), read(4), read(8), read(12));
        if vs == 0 && ve == 0 {
            break;
        }
        if ps == 0xffffffff {
            continue;
        }
        ensure!(
            ve >= vs && ve - vs <= 8 * 1024 * 1024,
            "Invalid OoT DMA entry"
        );
        let data = if pe == 0 {
            rom.get(ps..ps + (ve - vs))
                .context("Invalid OoT DMA entry")?
                .to_vec()
        } else {
            ensure!(ps < pe && pe <= rom.len(), "Invalid OoT DMA entry");
            crunch64::yaz0::decompress(&rom[ps..pe])
                .map_err(|e| anyhow::anyhow!("{e}"))?
                .into_vec()
        };
        ensure!(data.len() == ve - vs, "OoT decompressed size mismatch");
        total += data.len();
        ensure!(
            total <= 96 * 1024 * 1024,
            "OoT source expansion exceeded budget"
        );
        by_hash.insert(Sha1::digest(&data).into(), data);
    }
    for (digest, length) in oot_common::OOT_COMMON_FILES.iter() {
        let data = by_hash
            .get(digest)
            .context("This Ocarina of Time ROM is not an NTSC 1.0, 1.1 or 1.2 ROM")?;
        ensure!(data.len() == *length, "OoT shared file length differs");
        source.extend_from_slice(data);
    }
    Ok(source)
}

/// Compresses the uncompressed image into the cartridge layout: segments in DMA order, each
/// 16-byte aligned, the DMA table rewritten with the positions used, the rest padded as the
/// shipping build pads it. The caller recomputes the header checksum.
pub fn pack(raw: &[u8], plan: &Plan) -> Result<Vec<u8>> {
    let mut output = vec![0u8; plan.output_size];
    let mut cursor = 0usize;
    let mut placed = Vec::with_capacity(plan.entries.len());
    for &(vs, ve, ps, pe) in plan.entries {
        if ps == 0xffffffff {
            placed.push((vs, ve, ps, pe));
            continue;
        }
        let data = raw.get(vs..ve).context("Packing source range invalid")?;
        let encoded;
        let bytes = if pe != 0 {
            encoded = crunch64::yaz0::compress(data).map_err(|e| anyhow::anyhow!("{e}"))?;
            &encoded[..]
        } else {
            data
        };
        let start = cursor;
        let end = (start + bytes.len() + 15) & !15;
        output
            .get_mut(start..start + bytes.len())
            .context("The packed ROM exceeds the cartridge size")?
            .copy_from_slice(bytes);
        placed.push((vs, ve, start, if pe != 0 { end } else { 0 }));
        cursor = end;
    }
    for (i, value) in output.iter_mut().enumerate().skip(cursor) {
        *value = (i & 255) as u8;
    }
    for (i, &(vs, ve, ps, pe)) in placed.iter().enumerate() {
        for (j, value) in [vs, ve, ps, pe].into_iter().enumerate() {
            let at = plan.dma_start + i * 16 + j * 4;
            output
                .get_mut(at..at + 4)
                .context("DMA table outside the ROM")?
                .copy_from_slice(&(value as u32).to_be_bytes());
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_real_mio0_bytes_without_replacing_original() {
        let input = vec![7u8; 128];
        let encoded = crunch64::mio0::compress(&input).unwrap();
        let mut rom = vec![0u8; 16];
        rom.extend_from_slice(&encoded);
        let expanded = sm64_source(&rom, 1.0).unwrap();
        assert_eq!(&expanded[..rom.len()], rom.as_slice());
        assert!(expanded.windows(input.len()).any(|window| window == input));
    }

    #[test]
    fn rejects_unbounded_asset_and_a_rom_that_is_not_oot() {
        let mut rom = vec![0u8; 32];
        rom[..4].copy_from_slice(b"MIO0");
        rom[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(sm64_source(&rom, 1.0).is_err());
        assert!(oot_source(&rom).is_err());
    }

    #[test]
    fn packing_follows_segment_sizes() {
        static ENTRIES: [(usize, usize, usize, usize); 2] =
            [(0, 0x20, 0, 0), (0x20, 0x220, 0x20, 0x40)];
        let plan = Plan {
            output_size: 0x400,
            dma_start: 0x10,
            entries: &ENTRIES,
        };
        let mut raw = vec![0u8; 0x220];
        let packed = pack(&raw, &plan).unwrap();
        // A segment that compresses differently moves what follows and updates the table.
        for (i, byte) in raw[0x20..].iter_mut().enumerate() {
            *byte = (i * 37 % 251) as u8;
        }
        let repacked = pack(&raw, &plan).unwrap();
        assert_ne!(packed, repacked);
        let rom_end = u32::from_be_bytes(repacked[0x2c..0x30].try_into().unwrap()) as usize;
        assert!(rom_end > 0x40 && rom_end % 16 == 0);
    }
}
