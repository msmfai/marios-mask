# Public-source boundary

This repository contains only the project-authored standalone builder, release
packaging, documentation, and one transparent three-input recipe per game the
release offers (Lite and Prerelease, at 20 and 30 fps).

It does not contain ROMs, extracted game assets, decompilation source trees,
Majora's Mask source context, or the private mod-development repository. The
builder accepts exact user-supplied inputs and constructs the output locally.

The recipe format records every operation as one of:

- copy bytes from the user's Majora's Mask input;
- copy bytes from the Super Mario 64 source derived locally from the user's
  Super Mario 64 input (the ROM, its decompressed assets, and their vertices
  converted to the import scale);
- copy bytes from the Ocarina of Time source derived locally from the user's
  Ocarina of Time input (the validated Talon object, then the files every NTSC
  revision shares, found by SHA-1);
- emit an explicit literal payload stored in the recipe; or
- copy bytes already emitted, preserving their original classification.

Each recipe pins the SHA-256 of the Majora's Mask input, both derived sources,
and its output. The builder then compresses that output into the cartridge
with the vendored `crunch64` compressor (MIT; `patcher/vendor/crunch64`). The verifier
reports byte totals for each origin class and a digest of the complete stored
literal payload. See [`patcher/recipe/FORMAT.md`](patcher/recipe/FORMAT.md).

This mechanical classification makes the recipe inspectable. It does not, by
itself, decide copyright ownership or grant rights in user-supplied games.

The Rust builder and project documentation are released under GPL-3.0-only.
Third-party Rust dependencies retain the licenses recorded by their projects
and locked versions.
