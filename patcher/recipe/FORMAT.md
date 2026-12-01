# MMRECP03 transparent recipe format

A release offers four games, each with its own recipe: `lite-20`, `lite-30`,
`prerelease-20` and `prerelease-30` (edition and frame rate). A recipe rebuilds
the game's uncompressed image; the builder then compresses it into the
cartridge (see "Packing" below).

All integers are unsigned little-endian. Commands are applied in order and
concatenated to form the output.

## Header

| Offset | Size | Meaning |
|---:|---:|---|
| 0 | 8 | ASCII `MMRECP03` |
| 8 | 8 | Output size |
| 16 | 32 | SHA-256 of decompressed Majora's Mask input |
| 48 | 32 | SHA-256 of the Super Mario 64 source (below) |
| 80 | 32 | SHA-256 of the Ocarina of Time source (below) |
| 112 | 32 | SHA-256 of output (the uncompressed image) |
| 144 | 4 | Command count |

## Commands

| Opcode | Payload | Meaning |
|---:|---|---|
| 0 | `u32 input_offset, u32 length` | Copy from Majora's Mask |
| 1 | `u32 input_offset, u32 length` | Copy from Super Mario 64 |
| 2 | `u32 length, byte[length]` | Emit the stored literal bytes |
| 3 | `u32 output_offset, u32 length` | Copy previously emitted output |
| 4 | `u32 input_offset, u32 length` | Copy from the Ocarina of Time source |

## Sources

Every source byte comes from the player's ROMs (`patcher/src/derived.rs`):

- **Super Mario 64 source:** the ROM, every MIO0 asset decompressed, and each
  of those with its 16-byte vertex coordinates divided by the import world
  scale, at both legal alignments.
- **Ocarina of Time source:** the validated stone-Talon object, then every
  decompressed file that is byte-identical in NTSC revisions 1.0, 1.1 and 1.2,
  in a fixed order and found by SHA-1 (`patcher/src/oot_common.rs` lists only
  hashes and lengths). Any NTSC revision gives the same source.

An output copy may overlap its destination, like an LZ back-reference. Each byte
inherits the classification of the byte it copies, so it cannot hide a new byte
class.

The decoder rejects incorrect input digests, zero-length commands, out-of-range
copies, references to unwritten output, output-size mismatches, trailing data,
and an incorrect output digest.

## Inspecting a recipe

From `patcher/`, run:

```sh
cargo run --release --features recipe-tool --bin marios-mask-recipe -- \
  verify <sm64.z64> <oot.z64> <decompressed-mm.z64> recipe/lite-20.mmrecipe
```

The report gives the transitive MM, SM64, OoT, and literal byte totals, the number of
bytes physically stored as literals, output-copy totals, and the SHA-256 of all
literal payloads in command order.

## Packing

`patcher/src/variants.rs` holds each game's cartridge layout, generated from
its build: the ROM size, the DMA table offset, and every segment's entry. The
builder writes the segments in DMA order, each 16-byte aligned, Yaz0-compressing
those the build compresses (the same pinned `crunch64` the ROM build uses,
vendored in `patcher/vendor/crunch64`), rewrites the DMA table with the
positions used, pads the rest as the build does, and recomputes the header
checksum. With the default choices this reproduces the release ROM byte for
byte, which the builder checks.

The repository keeps each recipe uncompressed so it can be inspected;
`patcher/build.rs` gzips it into the compiled builders.

## Build options record

The recipe always reconstructs the default build. Player choices are applied
afterwards, before packing, to two small records in the image, each located by
a unique marker:

| Record | Layout | Builder writes |
|---|---|---|
| `DSCECOLR` | marker, 6 x RGB, version `2`, guard `A5 1D 5A E1` | Mario's palette |
| `DSCEOPTS` | marker, version `1`, slot count `16`, 16 value bytes, guard `A5 1D 5A E1` | value bytes |

`DSCEOPTS` value slots:

| Slot | Meaning | Values |
|---|---|---|
| 0 | Game mode | `0` Standard, `1` Classic (default) |
| 1-15 | Reserved | `0` |

The builder writes choices, not rules: the ROM decides what each mode means,
and treats unknown values as the default. The builder rejects a missing,
duplicated, newer-version, or unguarded record.
