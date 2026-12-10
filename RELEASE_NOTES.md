# Mario's Mask Beta 1.8.0

Mario’s Mask combines Majora’s Mask and Super Mario 64 in one Nintendo 64 ROM
mod. The Prerelease edition includes Termina, Peach’s Castle, all 15 main SM64
courses, secret stages and the 120-star hunt. Play as Mario, Link, Deku Link,
Goron Link or Zora Link.

<img src="https://raw.githubusercontent.com/msmfai/marios-mask/main/site/readme-screenshots/link-lethal-lava-land.png" alt="Link collecting a star in Lethal Lava Land" width="720">

## Start playing

**[Build in your browser →](https://msmfai.github.io/marios-mask/)**

Choose your edition inside the builder:

| Edition | What you can play |
|---|---|
| **Prerelease** | The combined adventure, including the castle, SM64 courses and stars. This is an ongoing playtest; expect bugs. |
| **Lite** | Mario in Termina. Peach’s Castle stays shut and there are no SM64 stars. |

Both editions are included in every builder below. **Prerelease is an edition**,
not the experimental release channel; it is available in this Beta release.
Choose **20 fps** for real N64 hardware; **30 fps** is experimental.

You need your own supported US Majora’s Mask and Super Mario 64 ROMs, plus
NTSC Ocarina of Time 1.0, 1.1 or 1.2. Your files are processed locally and never uploaded.

## Download a builder

Use the browser link above or choose a standalone package:

| Platform | Download |
|---|---|
| Android | [MariosMaskBuilder-android.apk](https://github.com/msmfai/marios-mask/releases/download/beta-v1.8.0/MariosMaskBuilder-android.apk) |
| Linux (x86_64) | [MariosMaskBuilder-linux-x86_64.tar.gz](https://github.com/msmfai/marios-mask/releases/download/beta-v1.8.0/MariosMaskBuilder-linux-x86_64.tar.gz) |
| Mac (Apple Silicon) | [MariosMaskBuilder-macos-apple-silicon.zip](https://github.com/msmfai/marios-mask/releases/download/beta-v1.8.0/MariosMaskBuilder-macos-apple-silicon.zip) |
| Mac (Intel) | [MariosMaskBuilder-macos-intel.zip](https://github.com/msmfai/marios-mask/releases/download/beta-v1.8.0/MariosMaskBuilder-macos-intel.zip) |
| Windows (x86_64) | [MariosMaskBuilder-windows-x86_64.zip](https://github.com/msmfai/marios-mask/releases/download/beta-v1.8.0/MariosMaskBuilder-windows-x86_64.zip) |
| Standalone browser builder | [MariosMaskBuilder-web.html](https://github.com/msmfai/marios-mask/releases/download/beta-v1.8.0/MariosMaskBuilder-web.html) |

## What’s new in 1.8.0

- Peach's Castle's mirror now reflects the player, Tatl and held equipment.
- Buy a Vanish Cap from Toad for a chance at a new perspective.
- Castle transition doors now place you on the playable side of the destination.
- Tick Tock Clock now selects its speed from the minute hand when you enter, and its wall pushers move in the correct direction.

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

The gameplay and memory checks completed during release preparation. The final correction was manually verified, including persistence after restarting; those broader suites were not repeated after that correction. All four final release variants were built and boot-checked. Builder reconstruction and package checks verify the distributed output against the release ROMs.

## Known issues

- The Prerelease edition can still have game-breaking bugs, especially at 30 fps.
- [Report an issue](https://github.com/msmfai/marios-mask/issues/new/choose) with the course or area, mission, character, emulator or hardware, and release version.
