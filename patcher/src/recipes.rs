//! The embedded recipes, unpacked from the form patcher/build.rs stores them in: the first in
//! full, each later one as copy/literal commands over an earlier one, all gzip-compressed.
use anyhow::{bail, ensure, Context, Result};
use std::io::Read;

include!(concat!(env!("OUT_DIR"), "/packed_recipes.rs"));

const DELTA_MAGIC: &[u8; 8] = b"MMDELT01";
const MAX_RECIPE_BYTES: usize = 64 * 1024 * 1024;

/// The transparent recipe named `name` (for example `lite-20`).
pub fn load(name: &str) -> Result<Vec<u8>> {
    load_at_depth(name, 0)
}

fn load_at_depth(name: &str, depth: usize) -> Result<Vec<u8>> {
    ensure!(depth < PACKED.len(), "Embedded recipes form a cycle");
    let Some(&(_, base, packed)) = PACKED
        .iter()
        .find(|(packed_name, _, _)| *packed_name == name)
    else {
        bail!("This builder does not carry the {name} recipe");
    };
    let mut data = Vec::new();
    flate2::read::GzDecoder::new(packed)
        .take(MAX_RECIPE_BYTES as u64 + 1)
        .read_to_end(&mut data)
        .context("Embedded recipe is damaged")?;
    ensure!(
        data.len() <= MAX_RECIPE_BYTES,
        "Embedded recipe is too large"
    );
    match base {
        None => Ok(data),
        Some(base) => apply_delta(&load_at_depth(base, depth + 1)?, &data),
    }
}

fn apply_delta(base: &[u8], delta: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        delta.len() >= 16 && &delta[..8] == DELTA_MAGIC,
        "Embedded recipe delta is damaged"
    );
    let size = u64::from_le_bytes(delta[8..16].try_into()?) as usize;
    ensure!(size <= MAX_RECIPE_BYTES, "Embedded recipe is too large");
    let mut output = Vec::with_capacity(size);
    let mut cursor = 16;
    let read = |at: usize| -> Result<usize> {
        Ok(u32::from_le_bytes(
            delta
                .get(at..at + 4)
                .context("Embedded recipe delta is truncated")?
                .try_into()?,
        ) as usize)
    };
    while cursor < delta.len() {
        match delta[cursor] {
            0 => {
                let (offset, length) = (read(cursor + 1)?, read(cursor + 5)?);
                let bytes = base
                    .get(offset..offset + length)
                    .context("Embedded recipe delta copies outside its base")?;
                output.extend_from_slice(bytes);
                cursor += 9;
            }
            1 => {
                let length = read(cursor + 1)?;
                let bytes = delta
                    .get(cursor + 5..cursor + 5 + length)
                    .context("Embedded recipe delta is truncated")?;
                output.extend_from_slice(bytes);
                cursor += 5 + length;
            }
            _ => bail!("Embedded recipe delta is damaged"),
        }
        ensure!(
            output.len() <= size,
            "Embedded recipe delta overruns its size"
        );
    }
    ensure!(output.len() == size, "Embedded recipe delta is incomplete");
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_copies_and_literals_rebuild_the_target() {
        let base = b"0123456789abcdef".repeat(4);
        let mut delta = DELTA_MAGIC.to_vec();
        delta.extend_from_slice(&20u64.to_le_bytes());
        delta.push(0);
        delta.extend_from_slice(&16u32.to_le_bytes());
        delta.extend_from_slice(&16u32.to_le_bytes());
        delta.push(1);
        delta.extend_from_slice(&4u32.to_le_bytes());
        delta.extend_from_slice(b"WXYZ");
        assert_eq!(apply_delta(&base, &delta).unwrap(), b"0123456789abcdefWXYZ");
        delta[17..21].copy_from_slice(&60u32.to_le_bytes());
        assert!(apply_delta(&base, &delta).is_err());
    }

    #[test]
    fn every_embedded_recipe_unpacks() {
        for (name, _, _) in PACKED {
            let recipe = load(name).unwrap();
            assert_eq!(&recipe[..8], b"MMRECP03", "{name}");
        }
    }
}
