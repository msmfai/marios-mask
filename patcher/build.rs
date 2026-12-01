//! Packs the transparent recipes into the build directory for embedding.
//!
//! The repository keeps every recipe uncompressed so tools/release_audit.py can read each command.
//! The four recipes of a release share most of their bytes, so the compiled builders carry the
//! first in full and each later one as a delta against an earlier one (the previous recipe at the
//! same frame rate, else the first), all gzip-compressed. `src/recipes.rs` reverses this and the
//! builder still checks every rebuilt recipe against its pinned image hash.
use std::fmt::Write as _;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const DELTA_MAGIC: &[u8; 8] = b"MMDELT01";
const WINDOW: usize = 32;
const STEP: usize = 4;
const BUCKET_BITS: u32 = 22;
const CHAIN: usize = 24;
const EMPTY: u32 = u32::MAX;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let recipes = manifest.join("recipe");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed={}", recipes.display());
    let mut names: Vec<String> = fs::read_dir(&recipes)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.unwrap().path();
            let name = path
                .file_name()?
                .to_str()?
                .strip_suffix(".mmrecipe")?
                .to_owned();
            println!("cargo:rerun-if-changed={}", path.display());
            Some(name)
        })
        .collect();
    names.sort();

    let mut table = String::from("pub static PACKED: &[(&str, Option<&str>, &[u8])] = &[\n");
    let mut done: Vec<(String, Vec<u8>)> = Vec::new();
    for name in &names {
        let data = fs::read(recipes.join(format!("{name}.mmrecipe"))).unwrap();
        let rate = name.rsplit('-').next().unwrap_or("");
        let base = done
            .iter()
            .rev()
            .find(|(other, _)| other.rsplit('-').next() == Some(rate))
            .or_else(|| done.first());
        let payload = match base {
            Some((_, base)) => delta(base, &data),
            None => data.clone(),
        };
        let file = format!("{name}.packed.gz");
        write_gzip(&out.join(&file), &payload);
        let base_name = match base {
            Some((other, _)) => format!("Some({other:?})"),
            None => "None".to_owned(),
        };
        writeln!(
            table,
            "    ({name:?}, {base_name}, include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{file}\"))),"
        )
        .unwrap();
        done.push((name.clone(), data));
    }
    table.push_str("];\n");
    fs::write(out.join("packed_recipes.rs"), table).unwrap();
}

fn write_gzip(path: &Path, data: &[u8]) {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(data).unwrap();
    fs::write(path, encoder.finish().unwrap()).unwrap();
}

fn hash(window: &[u8]) -> usize {
    let mut value = 0xcbf2_9ce4_8422_2325u64;
    for &byte in window {
        value = (value ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    (value >> (64 - BUCKET_BITS)) as usize
}

/// Copy/literal commands that rebuild `target` from `base`:
/// `0, u32 offset, u32 length` copies from base; `1, u32 length, bytes` emits literals.
fn delta(base: &[u8], target: &[u8]) -> Vec<u8> {
    let mut heads = vec![EMPTY; 1 << BUCKET_BITS];
    let mut next = vec![EMPTY; base.len() / STEP + 1];
    let mut position = 0;
    while position + WINDOW <= base.len() {
        let bucket = hash(&base[position..position + WINDOW]);
        next[position / STEP] = heads[bucket];
        heads[bucket] = position as u32;
        position += STEP;
    }

    let mut output = Vec::with_capacity(target.len() / 4);
    output.extend_from_slice(DELTA_MAGIC);
    output.extend_from_slice(&(target.len() as u64).to_le_bytes());
    let mut literal_start = 0;
    let mut cursor = 0;
    while cursor + WINDOW <= target.len() {
        let mut best = (0usize, 0usize);
        let mut candidate = heads[hash(&target[cursor..cursor + WINDOW])];
        let mut checked = 0;
        while candidate != EMPTY && checked < CHAIN {
            let start = candidate as usize;
            let length = base[start..]
                .iter()
                .zip(&target[cursor..])
                .take_while(|(a, b)| a == b)
                .count();
            if length > best.1 {
                best = (start, length);
            }
            candidate = next[start / STEP];
            checked += 1;
        }
        if best.1 < WINDOW {
            cursor += 1;
            continue;
        }
        // Extend backwards over bytes that would otherwise be literals.
        let (mut start, mut length) = best;
        while cursor > literal_start && start > 0 && base[start - 1] == target[cursor - 1] {
            start -= 1;
            cursor -= 1;
            length += 1;
        }
        if literal_start < cursor {
            push_literal(&mut output, &target[literal_start..cursor]);
        }
        output.push(0);
        output.extend_from_slice(&(start as u32).to_le_bytes());
        output.extend_from_slice(&(length as u32).to_le_bytes());
        cursor += length;
        literal_start = cursor;
    }
    if literal_start < target.len() {
        push_literal(&mut output, &target[literal_start..]);
    }
    output
}

fn push_literal(output: &mut Vec<u8>, bytes: &[u8]) {
    output.push(1);
    output.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    output.extend_from_slice(bytes);
}
