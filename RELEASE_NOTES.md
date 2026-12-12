# Mario's Mask Beta 1.9.0

Beta 1.9.0 is a stable release: it promotes 1 changes that passed the full release checks.

## Choose your adventure

Mario's Mask combines Majora's Mask and Super Mario 64 in one Nintendo 64 ROM mod. Play as Mario, Link, Deku Link, Goron Link or Zora Link.

| Edition | What you can play |
|---|---|
| **Prerelease** | The combined adventure: Majora's Mask, Peach's Castle, all 15 main SM64 courses, secret stages and the 120-star hunt. Expect bugs. |
| **Lite** | Mario in Termina. Peach's Castle stays shut; no SM64 stars. |

Both editions are choices inside every builder. Prerelease is an edition, separate from the experimental release channel. Choose **20 fps** for real N64 hardware; **30 fps** is experimental.

Bring your own supported US Majora's Mask and Super Mario 64 ROMs, plus NTSC Ocarina of Time 1.0, 1.1 or 1.2. Files are processed locally.

## Downloads

Build locally in your browser at https://msmfai.github.io/marios-mask/. A self-contained `MariosMaskBuilder-web.html` is also available under Assets.

- [MariosMaskBuilder-android.apk](https://github.com/msmfai/marios-mask/releases/download/beta-v1.9.0/MariosMaskBuilder-android.apk)
- [MariosMaskBuilder-linux-x86_64.tar.gz](https://github.com/msmfai/marios-mask/releases/download/beta-v1.9.0/MariosMaskBuilder-linux-x86_64.tar.gz)
- [MariosMaskBuilder-macos-apple-silicon.zip](https://github.com/msmfai/marios-mask/releases/download/beta-v1.9.0/MariosMaskBuilder-macos-apple-silicon.zip)
- [MariosMaskBuilder-macos-intel.zip](https://github.com/msmfai/marios-mask/releases/download/beta-v1.9.0/MariosMaskBuilder-macos-intel.zip)
- [MariosMaskBuilder-web.html](https://github.com/msmfai/marios-mask/releases/download/beta-v1.9.0/MariosMaskBuilder-web.html)
- [MariosMaskBuilder-windows-x86_64.zip](https://github.com/msmfai/marios-mask/releases/download/beta-v1.9.0/MariosMaskBuilder-windows-x86_64.zip)

## Changes

- Release page: accept ROMs by commit on release, not by local branch name.

## Roadmap

The planned order is:

1. **SM64 accuracy.** Make the imported Super Mario 64 gameplay behave exactly as
   it did in the original engine.
2. **30 fps on real consoles.** Optimize the engine for 30 fps on original
   Nintendo 64 hardware.
3. **Mario’s Mask Deluxe.** Add new content and a new storyline.

The 30 fps optimization work will also be the basis for separate releases:

- **A ROM-hack development kit** for making hacks with content from both games.
- **An optimized Majora’s Mask ROM**, plus **arbitrary frame-rate support for
  the PC port**.

These are planned milestones, not features included in the current release.

## Validation

- The uninstrumented 8 MiB release build passed the exhaustive vanilla-MM area-memory comparison.
- The downloaded builder is required to reproduce the approved ROM byte-for-byte from both supported Majora's Mask input forms.

## Known issues

- The Prerelease edition can still have game-breaking bugs, especially at 30 fps.
- [Report an issue](https://github.com/msmfai/marios-mask/issues/new/choose) with the course or area, mission, character, emulator or hardware, and release version.
