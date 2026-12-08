use anyhow::{bail, ensure, Context, Result};
use flate2::read::GzDecoder;
use sha1::{Digest, Sha1};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

#[cfg(all(target_os = "android", feature = "android-jni"))]
mod android;

#[cfg(feature = "web")]
mod web;

pub mod derived;
pub mod oot;
pub mod recipe;
pub mod recipes;
pub mod variants;

const MAX_INPUT_SIZE: usize = 128 * 1024 * 1024;
const DMADATA_START: usize = 0x1A500;
const SM64_SHA1: &str = "9bef1128717f958171a4afac3ed78ee2bb4e86ce";
const MM_COMPRESSED_SHA1: &str = "d6133ace5afaa0882cf214cf88daba39e266c078";
const MM_DECOMPRESSED_SHA1: &str = "7f5630dbc4d5d61d6276213210c4d5cdd83a47d6";
const MARIO_COLOR_MAGIC: &[u8; 8] = b"DSCECOLR";
const MARIO_COLOR_VERSION: u8 = 2;
const MARIO_COLOR_GUARD: &[u8; 4] = &[0xA5, 0x1D, 0x5A, 0xE1];
const MARIO_COLOR_V1_TRAILER: &[u8; 5] = &[1, 0xA5, 0x1D, 0x5A, 0xE1];
// Player choices that change the game rather than its looks. The ROM owns
// what each choice means; the builder only writes the chosen values. See
// FORMAT.md, "Build options record".
const BUILD_OPTIONS_MAGIC: &[u8; 8] = b"DSCEOPTS";
const BUILD_OPTIONS_VERSION: u8 = 1;
const BUILD_OPTIONS_SLOTS: usize = 16;
const BUILD_OPTIONS_GUARD: &[u8; 4] = &[0xA5, 0x1D, 0x5A, 0xE1];
const BUILD_OPTION_GAME_MODE: usize = 0;

pub type MarioPalette = [[u8; 3]; 6];

/// How the game plays. Standard is the default (since Beta 1.5.0) and the
/// release the private gates verify byte-for-byte; every other mode differs
/// only in the options record.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GameMode {
    #[default]
    Standard,
    Classic,
}

impl GameMode {
    /// Modes a player can choose today. Challenge mode is announced in the
    /// builders but has no record value until it ships.
    pub const ALL: [GameMode; 2] = [GameMode::Standard, GameMode::Classic];

    pub fn name(self) -> &'static str {
        match self {
            GameMode::Standard => "standard",
            GameMode::Classic => "classic",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            GameMode::Standard => "Standard",
            GameMode::Classic => "Classic",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            GameMode::Standard => "No Enhanced Mode. Firing Mario from the Bow costs 5 arrows.",
            GameMode::Classic => "Enhanced Mode on D-Up. Firing Mario from the Bow costs 1 arrow.",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.name().eq_ignore_ascii_case(value))
    }

    fn record_value(self) -> u8 {
        match self {
            GameMode::Standard => 0,
            GameMode::Classic => 1,
        }
    }
}

/// Which game: Lite (Mario in Termina, the contained and stable edition) or Prerelease (Termina
/// and the whole Super Mario 64 game, a playtest build: expect bugs).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Edition {
    #[default]
    Lite,
    Prerelease,
}

impl Edition {
    pub const ALL: [Edition; 2] = [Edition::Lite, Edition::Prerelease];

    pub fn name(self) -> &'static str {
        match self {
            Edition::Lite => "lite",
            Edition::Prerelease => "prerelease",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Edition::Lite => "Lite",
            Edition::Prerelease => "Prerelease",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Edition::Lite => "Mario in Termina. Peach's Castle stays shut; no stars.",
            Edition::Prerelease => {
                "Termina and the whole Super Mario 64 game. This is a playtest build: expect bugs."
            }
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|edition| edition.name().eq_ignore_ascii_case(value))
    }
}

/// An edition at a frame rate: one of the four ROMs a release offers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Variant {
    pub edition: Edition,
    pub fps: u8,
}

impl Variant {
    /// 20 fps is recommended on a real N64; 30 fps is experimental.
    pub const FRAME_RATES: [u8; 2] = [20, 30];

    pub fn new(edition: Edition, fps: u8) -> Result<Self> {
        ensure!(Self::FRAME_RATES.contains(&fps), "Choose 20 or 30 fps.");
        Ok(Self { edition, fps })
    }

    pub fn name(self) -> String {
        format!("{}-{}", self.edition.name(), self.fps)
    }

    pub fn fps_summary(fps: u8) -> &'static str {
        if fps == 30 {
            "EXPERIMENTAL 30 fps: Mario runs at native 30 fps; the Zelda world is upscaled."
        } else {
            "20 fps: recommended on a real N64 / console."
        }
    }
}

impl Default for Variant {
    fn default() -> Self {
        Self {
            edition: Edition::Lite,
            fps: 20,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BuildOptions {
    pub mario_palette: MarioPalette,
    pub game_mode: GameMode,
    pub variant: Variant,
}

impl BuildOptions {
    // Model light-group order: overalls, cap/shirt, gloves, shoes, skin, hair.
    pub const LINK_IS_REAL: MarioPalette = [
        [133, 56, 37],
        [30, 105, 27],
        [255, 255, 236],
        [71, 51, 42],
        [248, 191, 153],
        [222, 164, 69],
    ];
    pub const ORIGINAL_MARIO: MarioPalette = [
        [0, 0, 255],
        [255, 0, 0],
        [255, 255, 255],
        [114, 28, 14],
        [254, 193, 121],
        [115, 6, 0],
    ];
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            mario_palette: Self::LINK_IS_REAL,
            game_mode: GameMode::default(),
            variant: Variant::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct DmaEntry {
    vrom_start: u32,
    vrom_end: u32,
    rom_start: u32,
    rom_end: u32,
}

impl DmaEntry {
    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() >= 16, "truncated Majora's Mask DMA table");
        Ok(Self {
            vrom_start: be32(bytes, 0)?,
            vrom_end: be32(bytes, 4)?,
            rom_start: be32(bytes, 8)?,
            rom_end: be32(bytes, 12)?,
        })
    }

    fn is_end(self) -> bool {
        self.vrom_start == 0 && self.vrom_end == 0 && self.rom_start == 0 && self.rom_end == 0
    }

    fn is_syms(self) -> bool {
        self.rom_start == u32::MAX && self.rom_end == u32::MAX
    }

    fn write(self, output: &mut [u8], offset: usize) -> Result<()> {
        ensure!(
            offset + 16 <= output.len(),
            "Majora's Mask DMA table exceeds the ROM"
        );
        for (index, value) in [self.vrom_start, self.vrom_end, self.rom_start, self.rom_end]
            .iter()
            .enumerate()
        {
            output[offset + index * 4..offset + index * 4 + 4]
                .copy_from_slice(&value.to_be_bytes());
        }
        Ok(())
    }
}

pub fn build_from_paths<F>(
    sm64_path: &Path,
    oot_path: &Path,
    mm_path: &Path,
    output_path: &Path,
    progress: F,
) -> Result<()>
where
    F: FnMut(&str),
{
    build_from_paths_with_options(
        sm64_path,
        oot_path,
        mm_path,
        output_path,
        BuildOptions::default(),
        progress,
    )
}

pub fn build_from_paths_with_options<F>(
    sm64_path: &Path,
    oot_path: &Path,
    mm_path: &Path,
    output_path: &Path,
    options: BuildOptions,
    mut progress: F,
) -> Result<()>
where
    F: FnMut(&str),
{
    ensure!(
        sm64_path != mm_path && sm64_path != oot_path && oot_path != mm_path,
        "Choose three different ROM files."
    );
    ensure!(
        output_path != sm64_path && output_path != oot_path && output_path != mm_path,
        "The output cannot overwrite an input ROM."
    );

    progress("Reading Super Mario 64…");
    let sm64_input =
        fs::read(sm64_path).with_context(|| format!("Could not read {}", sm64_path.display()))?;
    progress("Reading Ocarina of Time…");
    let oot_input =
        fs::read(oot_path).with_context(|| format!("Could not read {}", oot_path.display()))?;
    progress("Reading Majora's Mask…");
    let mm_input =
        fs::read(mm_path).with_context(|| format!("Could not read {}", mm_path.display()))?;

    let output =
        build_from_rom_bytes_with_options(sm64_input, oot_input, mm_input, options, &mut progress)?;

    progress("Writing Mario's Mask…");
    write_atomic(output_path, &output)?;
    progress("Done!");
    Ok(())
}

pub fn build_from_rom_bytes_with_options<F>(
    sm64_input: Vec<u8>,
    oot_input: Vec<u8>,
    mm_input: Vec<u8>,
    options: BuildOptions,
    mut progress: F,
) -> Result<Vec<u8>>
where
    F: FnMut(&str),
{
    progress("Checking Super Mario 64…");
    let sm64 = normalize_rom_input(sm64_input).context("Could not read the Super Mario 64 ROM")?;
    ensure_sha1(&sm64, SM64_SHA1, "Super Mario 64 US")?;

    progress("Checking Ocarina of Time…");
    let oot = normalize_rom_input(oot_input).context("Could not read the Ocarina of Time ROM")?;
    let oot_source = derived::oot_source(&oot)
        .context("Ocarina of Time must be an NTSC Nintendo 64 ROM (revision 1.0, 1.1 or 1.2)")?;

    progress("Checking Majora's Mask…");
    let mm_input = normalize_rom_input(mm_input).context("Could not read the Majora's Mask ROM")?;
    let mm_hash = sha1_hex(&mm_input);
    let mm = if mm_hash == MM_DECOMPRESSED_SHA1 {
        mm_input
    } else if mm_hash == MM_COMPRESSED_SHA1 {
        progress("Decompressing Majora's Mask…");
        decompress_mm(&mm_input)?
    } else {
        bail!("Majora's Mask must be the NTSC-US revision (compressed or decompressed). Found SHA-1 {mm_hash}");
    };
    ensure_sha1(&mm, MM_DECOMPRESSED_SHA1, "decompressed Majora's Mask US")?;

    let variant = variants::find(options.variant)?;
    progress("Expanding Super Mario 64…");
    let sm64_source = derived::sm64_source(&sm64, variants::WORLD_SCALE)?;

    progress("Combining all three ROMs…");
    let patch = variant.recipe()?;
    let (mut image, _) = recipe::apply(&patch, &mm, &sm64_source, &oot, &oot_source)
        .context("Could not apply the embedded three-ROM recipe")?;
    ensure_sha1(&image, variant.image_sha1, "Mario's Mask image")?;

    // The colour and game-option records are inside compressed segments of the cartridge, so
    // they are written into the uncompressed image, which is then packed.
    progress("Applying Mario colours…");
    let mut changed = apply_mario_palette(&mut image, options.mario_palette)?;
    progress("Applying game options…");
    changed |= apply_build_options(&mut image, options)?;

    progress("Packing the cartridge…");
    let mut output = derived::pack(&image, &variant.plan)?;
    update_x105_checksum(&mut output)?;
    if !changed {
        // Default choices pack to the exact ROM the release was tested as.
        ensure_sha1(&output, variant.output_sha1, "Mario's Mask output")?;
    }
    Ok(output)
}

/// Finds the unique `magic` and returns the offset just past it.
fn find_record(output: &[u8], magic: &[u8], name: &str) -> Result<usize> {
    let mut matches = output
        .windows(magic.len())
        .enumerate()
        .filter_map(|(offset, bytes)| (bytes == magic).then_some(offset));
    let offset = matches.next().with_context(|| {
        format!("This Mario's Mask recipe does not contain the patchable {name} record")
    })?;
    ensure!(
        matches.next().is_none(),
        "{name} record is not unique in the built ROM"
    );
    Ok(offset + magic.len())
}

/// Writes the chosen option values. Returns whether any byte changed.
fn apply_build_options(output: &mut [u8], options: BuildOptions) -> Result<bool> {
    let header = find_record(output, BUILD_OPTIONS_MAGIC, "game options")?;
    let values = header + 2;
    let guard = values + BUILD_OPTIONS_SLOTS;
    ensure!(
        guard + BUILD_OPTIONS_GUARD.len() <= output.len()
            && output[header] == BUILD_OPTIONS_VERSION
            && output[header + 1] as usize == BUILD_OPTIONS_SLOTS
            && &output[guard..guard + BUILD_OPTIONS_GUARD.len()] == BUILD_OPTIONS_GUARD,
        "game options record has an unsupported version or damaged guard"
    );
    let slot = values + BUILD_OPTION_GAME_MODE;
    let mode = options.game_mode.record_value();
    let changed = output[slot] != mode;
    output[slot] = mode;
    Ok(changed)
}

/// Writes the chosen palette. Returns whether any byte changed.
fn apply_mario_palette(output: &mut [u8], palette: MarioPalette) -> Result<bool> {
    let palette_offset = find_record(output, MARIO_COLOR_MAGIC, "Mario colour")?;
    let palette_bytes: Vec<u8> = palette.into_iter().flatten().collect();
    let version_offset = palette_offset + palette_bytes.len();
    let guard_offset = version_offset + 1;
    let changed = if guard_offset + MARIO_COLOR_GUARD.len() <= output.len()
        && output[version_offset] == MARIO_COLOR_VERSION
        && &output[guard_offset..guard_offset + MARIO_COLOR_GUARD.len()] == MARIO_COLOR_GUARD
    {
        let changed = output[palette_offset..version_offset] != palette_bytes;
        output[palette_offset..version_offset].copy_from_slice(&palette_bytes);
        changed
    } else {
        // Development compatibility for the Alpha 0.11.5 recipe. Version 1
        // exposed only cap/shirt RGB; no released builder ever pairs this
        // source with that recipe, but accepting it keeps recipe regeneration
        // and old-fixture tests possible while the next release is staged.
        let v1_trailer = palette_offset + 3;
        ensure!(
            v1_trailer + MARIO_COLOR_V1_TRAILER.len() <= output.len()
                && &output[v1_trailer..v1_trailer + MARIO_COLOR_V1_TRAILER.len()]
                    == MARIO_COLOR_V1_TRAILER,
            "Mario colour record has an unsupported version or damaged guard"
        );
        let changed = output[palette_offset..palette_offset + 3] != palette[1];
        output[palette_offset..palette_offset + 3].copy_from_slice(&palette[1]);
        changed
    };
    Ok(changed)
}

fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).with_context(|| format!("Could not create {}", parent.display()))?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("MariosMask.z64");
    let temporary: PathBuf = parent.join(format!(".{name}.{}.tmp", std::process::id()));
    let result = (|| -> Result<()> {
        let mut file = fs::File::create(&temporary)
            .with_context(|| format!("Could not create {}", temporary.display()))?;
        file.write_all(data)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
            .with_context(|| format!("Could not save {}", path.display()))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn normalize_rom_input(data: Vec<u8>) -> Result<Vec<u8>> {
    ensure!(
        data.len() <= MAX_INPUT_SIZE,
        "Input is too large to be a ROM"
    );
    let unpacked = if data.starts_with(b"PK\x03\x04") {
        read_zip(&data)?
    } else if data.starts_with(b"\x1F\x8B\x08") {
        read_limited(GzDecoder::new(Cursor::new(data)), "gzip ROM")?
    } else {
        data
    };
    normalize_byte_order(unpacked)
}

fn read_zip(data: &[u8]) -> Result<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(data)).context("Invalid ZIP file")?;
    let files: Vec<usize> = (0..archive.len())
        .filter(|index| {
            archive
                .by_index(*index)
                .map(|entry| !entry.is_dir() && !is_archive_metadata(entry.name()))
                .unwrap_or(false)
        })
        .collect();
    let roms: Vec<usize> = files
        .iter()
        .copied()
        .filter(|index| {
            archive
                .by_index(*index)
                .ok()
                .and_then(|entry| {
                    Path::new(entry.name())
                        .extension()
                        .map(|value| value.to_ascii_lowercase())
                })
                .is_some_and(|extension| {
                    matches!(extension.to_str(), Some("z64" | "v64" | "n64" | "rom"))
                })
        })
        .collect();
    let candidates = if roms.is_empty() { &files } else { &roms };
    ensure!(
        candidates.len() == 1,
        "ZIP files must contain exactly one ROM"
    );
    let entry = archive
        .by_index(candidates[0])
        .context("Could not read the ROM inside the ZIP")?;
    read_limited(entry, "ZIP ROM")
}

fn is_archive_metadata(name: &str) -> bool {
    let path = Path::new(name);
    path.components()
        .any(|component| component.as_os_str() == "__MACOSX")
        || path
            .file_name()
            .and_then(|value| value.to_str())
            .is_some_and(|value| value.starts_with("._") || value == ".DS_Store")
}

fn read_limited<R: Read>(reader: R, label: &str) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    reader
        .take((MAX_INPUT_SIZE + 1) as u64)
        .read_to_end(&mut output)
        .with_context(|| format!("Could not decompress {label}"))?;
    ensure!(output.len() <= MAX_INPUT_SIZE, "{label} is too large");
    Ok(output)
}

fn normalize_byte_order(mut data: Vec<u8>) -> Result<Vec<u8>> {
    ensure!(data.len() >= 4, "ROM is truncated");
    match &data[..4] {
        b"\x80\x37\x12\x40" => {}
        b"\x37\x80\x40\x12" => {
            ensure!(data.len() % 2 == 0, "byte-swapped ROM has an odd size");
            for pair in data.chunks_exact_mut(2) {
                pair.swap(0, 1);
            }
        }
        b"\x40\x12\x37\x80" => {
            ensure!(data.len() % 4 == 0, "little-endian ROM has a non-word size");
            for word in data.chunks_exact_mut(4) {
                word.reverse();
            }
        }
        _ => bail!("Not a recognised N64 ROM"),
    }
    Ok(data)
}

fn decompress_mm(input: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        input.len() > DMADATA_START + 16,
        "Majora's Mask ROM is truncated"
    );
    let mut entries = Vec::new();
    for index in 0..4096usize {
        let offset = DMADATA_START + index * 16;
        ensure!(
            offset + 16 <= input.len(),
            "Majora's Mask DMA table has no terminator"
        );
        let entry = DmaEntry::from_bytes(&input[offset..offset + 16])?;
        if entry.is_end() {
            break;
        }
        ensure!(
            entry.vrom_start <= entry.vrom_end,
            "Majora's Mask DMA entry is reversed"
        );
        entries.push(entry);
    }
    ensure!(!entries.is_empty(), "Majora's Mask DMA table is empty");
    let last_vrom = entries.last().unwrap().vrom_end as usize;
    let output_len = round_up(last_vrom, 17);
    ensure!(
        output_len <= MAX_INPUT_SIZE,
        "decompressed Majora's Mask ROM is implausibly large"
    );
    let mut output = vec![0u8; output_len];

    for entry in &entries {
        if entry.is_syms() {
            continue;
        }
        let vstart = entry.vrom_start as usize;
        let vend = entry.vrom_end as usize;
        ensure!(
            vend <= output.len(),
            "Majora's Mask virtual segment exceeds the ROM"
        );
        let segment = if entry.rom_end != 0 {
            let start = entry.rom_start as usize;
            let end = entry.rom_end as usize;
            ensure!(
                start < end && end <= input.len(),
                "Majora's Mask compressed segment exceeds the ROM"
            );
            yaz0_decompress(&input[start..end])?
        } else {
            let start = entry.rom_start as usize;
            let end = start
                .checked_add(vend - vstart)
                .context("Majora's Mask segment overflow")?;
            ensure!(end <= input.len(), "Majora's Mask segment exceeds the ROM");
            input[start..end].to_vec()
        };
        ensure!(
            segment.len() == vend - vstart,
            "Majora's Mask segment decompressed to the wrong size"
        );
        output[vstart..vend].copy_from_slice(&segment);
    }

    for (index, entry) in entries.iter().enumerate() {
        let rewritten = if entry.is_syms() {
            *entry
        } else {
            DmaEntry {
                vrom_start: entry.vrom_start,
                vrom_end: entry.vrom_end,
                rom_start: entry.vrom_start,
                rom_end: 0,
            }
        };
        rewritten.write(&mut output, DMADATA_START + index * 16)?;
    }
    output[DMADATA_START + entries.len() * 16..DMADATA_START + entries.len() * 16 + 16].fill(0);
    output[round_up(last_vrom, 12)..output_len].fill(0xFF);
    update_x105_checksum(&mut output)?;
    Ok(output)
}

fn yaz0_decompress(input: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        input.len() >= 16 && &input[..4] == b"Yaz0",
        "Invalid Yaz0 segment"
    );
    let expected = be32(input, 4)? as usize;
    ensure!(expected <= MAX_INPUT_SIZE, "Yaz0 segment is too large");
    let mut output = Vec::with_capacity(expected);
    let mut source = 16usize;
    let mut code = 0u8;
    let mut bits = 0u8;
    while output.len() < expected {
        if bits == 0 {
            ensure!(source < input.len(), "truncated Yaz0 control stream");
            code = input[source];
            source += 1;
            bits = 8;
        }
        if code & 0x80 != 0 {
            ensure!(source < input.len(), "truncated Yaz0 literal");
            output.push(input[source]);
            source += 1;
        } else {
            ensure!(source + 2 <= input.len(), "truncated Yaz0 back-reference");
            let first = input[source];
            let second = input[source + 1];
            source += 2;
            let distance = (((first as usize & 0x0F) << 8) | second as usize) + 1;
            ensure!(distance <= output.len(), "invalid Yaz0 back-reference");
            let mut length = (first >> 4) as usize;
            if length == 0 {
                ensure!(source < input.len(), "truncated Yaz0 long back-reference");
                length = input[source] as usize + 0x12;
                source += 1;
            } else {
                length += 2;
            }
            for _ in 0..length.min(expected - output.len()) {
                let value = output[output.len() - distance];
                output.push(value);
            }
        }
        code <<= 1;
        bits -= 1;
    }
    Ok(output)
}

fn update_x105_checksum(rom: &mut [u8]) -> Result<()> {
    ensure!(
        rom.len() >= 0x101000,
        "ROM is too small for its N64 checksum"
    );
    let mut t1 = 0xDF26_F436u32;
    let mut t2 = t1;
    let mut t3 = t1;
    let mut t4 = t1;
    let mut t5 = t1;
    let mut t6 = t1;
    for offset in (0x1000..0x101000).step_by(4) {
        let value = be32(rom, offset)?;
        let sum = t6.wrapping_add(value);
        if sum < t6 {
            t4 = t4.wrapping_add(1);
        }
        t6 = sum;
        t3 ^= value;
        let rotated = value.rotate_left(value & 31);
        t5 = t5.wrapping_add(rotated);
        if t2 > value {
            t2 ^= rotated;
        } else {
            t2 ^= t6 ^ value;
        }
        let boot = be32(rom, 0x750 + (offset & 0xFF))?;
        t1 = t1.wrapping_add(boot ^ value);
    }
    rom[0x10..0x14].copy_from_slice(&(t6 ^ t4 ^ t3).to_be_bytes());
    rom[0x14..0x18].copy_from_slice(&(t5 ^ t2 ^ t1).to_be_bytes());
    Ok(())
}

fn be32(data: &[u8], offset: usize) -> Result<u32> {
    let bytes: [u8; 4] = data
        .get(offset..offset + 4)
        .context("truncated big-endian word")?
        .try_into()
        .unwrap();
    Ok(u32::from_be_bytes(bytes))
}

fn round_up(value: usize, shift: u32) -> usize {
    let alignment = 1usize << shift;
    (value + alignment - 1) & !(alignment - 1)
}

fn sha1_hex(data: &[u8]) -> String {
    format!("{:x}", Sha1::digest(data))
}

fn ensure_sha1(data: &[u8], expected: &str, label: &str) -> Result<()> {
    let actual = sha1_hex(data);
    ensure!(
        actual == expected,
        "{label} has the wrong revision (SHA-1 {actual})"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_all_n64_byte_orders() {
        let canonical = vec![0x80, 0x37, 0x12, 0x40, 1, 2, 3, 4];
        let v64 = vec![0x37, 0x80, 0x40, 0x12, 2, 1, 4, 3];
        let n64 = vec![0x40, 0x12, 0x37, 0x80, 4, 3, 2, 1];
        assert_eq!(normalize_byte_order(canonical.clone()).unwrap(), canonical);
        assert_eq!(normalize_byte_order(v64).unwrap(), canonical);
        assert_eq!(normalize_byte_order(n64).unwrap(), canonical);
    }

    #[test]
    fn decompresses_yaz0_literals_and_overlapping_copy() {
        let mut encoded = b"Yaz0\0\0\0\x08\0\0\0\0\0\0\0\0".to_vec();
        encoded.extend_from_slice(&[0xE0, b'A', b'B', b'C', 0x30, 0x02]);
        assert_eq!(yaz0_decompress(&encoded).unwrap(), b"ABCABCAB");
    }

    #[test]
    fn zip_selects_the_only_rom_and_ignores_readme() {
        let destination = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(destination);
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file("README.txt", options).unwrap();
        writer.write_all(b"not a ROM").unwrap();
        writer.start_file("game.z64", options).unwrap();
        writer.write_all(b"\x80\x37\x12\x40rom bytes").unwrap();
        writer.start_file("__MACOSX/._game.z64", options).unwrap();
        writer.write_all(b"macOS metadata").unwrap();
        writer.start_file(".DS_Store", options).unwrap();
        writer.write_all(b"macOS metadata").unwrap();
        let archive = writer.finish().unwrap().into_inner();
        assert_eq!(read_zip(&archive).unwrap(), b"\x80\x37\x12\x40rom bytes");
    }

    #[test]
    fn patches_only_the_guarded_mario_palette_bytes() {
        let mut rom = vec![0u8; 0x200];
        rom[0x40..0x48].copy_from_slice(MARIO_COLOR_MAGIC);
        let default: Vec<u8> = BuildOptions::LINK_IS_REAL.into_iter().flatten().collect();
        rom[0x48..0x5A].copy_from_slice(&default);
        rom[0x5A] = MARIO_COLOR_VERSION;
        rom[0x5B..0x5F].copy_from_slice(MARIO_COLOR_GUARD);
        let before = rom.clone();
        let mut custom = BuildOptions::LINK_IS_REAL;
        custom[0] = [12, 34, 56];
        custom[5] = [65, 43, 21];
        apply_mario_palette(&mut rom, custom).unwrap();
        let custom: Vec<u8> = custom.into_iter().flatten().collect();
        assert_eq!(&rom[0x48..0x5A], custom.as_slice());
        assert_eq!(&rom[..0x48], &before[..0x48]);
        assert_eq!(&rom[0x5A..], &before[0x5A..]);
    }

    #[test]
    fn version_one_recipe_fallback_changes_only_cap_and_shirt() {
        let mut rom = vec![0u8; 0x80];
        rom[0x20..0x28].copy_from_slice(MARIO_COLOR_MAGIC);
        rom[0x28..0x2B].copy_from_slice(&[24, 88, 22]);
        rom[0x2B..0x30].copy_from_slice(MARIO_COLOR_V1_TRAILER);
        let before = rom.clone();
        apply_mario_palette(&mut rom, BuildOptions::ORIGINAL_MARIO).unwrap();
        assert_eq!(&rom[0x28..0x2B], &[255, 0, 0]);
        assert_eq!(&rom[..0x28], &before[..0x28]);
        assert_eq!(&rom[0x2B..], &before[0x2B..]);
    }

    fn options_record() -> Vec<u8> {
        let mut record = Vec::from(*BUILD_OPTIONS_MAGIC);
        record.push(BUILD_OPTIONS_VERSION);
        record.push(BUILD_OPTIONS_SLOTS as u8);
        // As released: every slot zero except the default game mode.
        let mut values = [0u8; BUILD_OPTIONS_SLOTS];
        values[BUILD_OPTION_GAME_MODE] = GameMode::default().record_value();
        record.extend(values);
        record.extend_from_slice(BUILD_OPTIONS_GUARD);
        record
    }

    #[test]
    fn game_mode_changes_only_its_slot() {
        let mut rom = vec![0x55u8; 0x40];
        rom.extend(options_record());
        rom.extend([0x66u8; 0x40]);
        let before = rom.clone();
        let classic = BuildOptions {
            game_mode: GameMode::Classic,
            ..BuildOptions::default()
        };
        apply_build_options(&mut rom, classic).unwrap();
        let slot = 0x40 + 8 + 2 + BUILD_OPTION_GAME_MODE;
        assert_eq!(rom[slot], 1);
        assert_eq!(&rom[..slot], &before[..slot]);
        assert_eq!(&rom[slot + 1..], &before[slot + 1..]);
        apply_build_options(&mut rom, BuildOptions::default()).unwrap();
        assert_eq!(rom, before);
    }

    #[test]
    fn game_modes_round_trip_by_name() {
        for mode in GameMode::ALL {
            assert_eq!(GameMode::parse(mode.name()), Some(mode));
        }
        assert_eq!(GameMode::parse("Classic"), Some(GameMode::Classic));
        assert_eq!(GameMode::parse("challenge"), None);
    }

    #[test]
    fn rejects_missing_duplicate_or_unguarded_options_records() {
        let options = BuildOptions::default();
        assert!(apply_build_options(&mut vec![0u8; 64], options).is_err());
        let record = options_record();
        let mut duplicate = [record.as_slice(), record.as_slice()].concat();
        assert!(apply_build_options(&mut duplicate, options).is_err());
        let mut damaged = record.clone();
        *damaged.last_mut().unwrap() = 0;
        assert!(apply_build_options(&mut damaged, options).is_err());
        let mut newer = record;
        newer[8] = BUILD_OPTIONS_VERSION + 1;
        assert!(apply_build_options(&mut newer, options).is_err());
    }

    #[test]
    fn rejects_missing_duplicate_or_unguarded_color_records() {
        assert!(apply_mario_palette(&mut vec![0u8; 64], BuildOptions::LINK_IS_REAL).is_err());

        let mut record = Vec::from(*MARIO_COLOR_MAGIC);
        record.extend(BuildOptions::LINK_IS_REAL.into_iter().flatten());
        record.push(MARIO_COLOR_VERSION);
        record.extend_from_slice(MARIO_COLOR_GUARD);
        let mut duplicate = [record.as_slice(), record.as_slice()].concat();
        assert!(apply_mario_palette(&mut duplicate, BuildOptions::LINK_IS_REAL).is_err());

        let mut damaged = record;
        *damaged.last_mut().unwrap() = 0;
        assert!(apply_mario_palette(&mut damaged, BuildOptions::LINK_IS_REAL).is_err());
    }
}
