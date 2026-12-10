# Mario's Mask

Mario’s Mask combines Majora’s Mask and Super Mario 64 in one Nintendo 64 ROM
mod. You can play as Mario in Termina, or as Link, Deku Link, Goron Link and
Zora Link in the SM64 courses.

**[Build in your browser →](https://msmfai.github.io/marios-mask/)** ·
**[Download a builder](https://github.com/msmfai/marios-mask/releases/latest)** ·
**[Report a bug](https://github.com/msmfai/marios-mask/issues/new/choose)**

Your game files are processed locally. They are never uploaded.

| Mario in Majora’s Mask | Link in Super Mario 64 |
|---|---|
| <img src="site/hero.png" alt="Mario on Great Bay Coast" width="360"> | <img src="site/readme-screenshots/link-lethal-lava-land.png" alt="Link collecting a star in Lethal Lava Land" width="360"> |

## Editions

Every builder offers both editions. **Choose Prerelease for the combined adventure.**

| Edition | What you can play |
|---|---|
| **Prerelease** | Majora’s Mask plus Peach’s Castle, all 15 main Super Mario 64 courses, secret stages and the 120-star hunt. Play across the two worlds as Mario, Link and Zelda’s transformations. This edition is still being playtested; expect bugs. |
| **Lite** | Mario in Termina: Majora’s Mask with Mario’s movement and abilities. Peach’s Castle stays shut and there are no SM64 stars. |

“Prerelease” is an edition you select inside the builder. You do not need a
separate download or an experimental release to play it.

Both editions offer **20 fps**, recommended for real N64 hardware, and an
experimental **30 fps** option.

## Super Mario 64 courses

The Prerelease opens Peach’s Castle and the world beyond its paintings. Explore
Bob-omb Battlefield, climb Whomp’s Fortress, dive into Jolly Roger Bay and work
your way through the main courses, Bowser stages and secret levels.

Collect stars, unlock castle doors, discover cap courses and tackle the original
missions with a choice of characters. Mario brings his familiar movement; Link,
Deku, Goron and Zora bring different ways to approach the same spaces.

- **Find new routes with Zelda’s equipment.** Hookshot across gaps and climb
  suitable fences and ledges to approach familiar challenges differently.
- **Use Mario’s power-ups.** Wing, Metal and Vanish Caps add their own traversal
  possibilities. Visit Toad’s shop in Peach’s Castle for supplies.
- **Keep track of the star hunt.** The Mushroom Kingdom pause panel shows course
  and star progress and lets you exit a course back to the castle.
- **Mix the soundtracks.** Select music and instrument settings independently,
  combining the sounds of the two games.

| Link in Whomp’s Fortress | Zora Link in Jolly Roger Bay |
|---|---|
| <img src="site/readme-screenshots/link-whomps-fortress.png" alt="Link at the tower in Whomp’s Fortress" width="360"> | <img src="site/readme-screenshots/zora-jolly-roger-bay.png" alt="Zora Link swimming beside the ship in Jolly Roger Bay" width="360"> |

The full-world integration is a work in progress. Imported objects, interactions,
cameras and scripted sequences may still behave differently from the original.
Please include the course, mission, character and release version when reporting
something that feels wrong.

## Mario in Majora’s Mask

Majora’s Mask’s story, three-day cycle, quests, dungeons and characters remain.
The Brother’s Mask lets you experience them with Mario’s movement, attacks,
voice and animations.

Run, punch, kick, crouch, crawl, swim, climb ledges, long-jump, side-flip,
triple-jump, wall-jump and ground-pound. Use momentum and aerial control to find
new routes through familiar places.

Mario can use adapted items, talk to characters, open doors and chests, carry
and throw objects, play songs and take part in the adventure’s encounters.
His interactions with Termina’s enemies and bosses translate hits, rebounds,
damage and other reactions into Mario’s moveset.

<img src="site/readme-screenshots/mario-swimming.png" alt="Mario swimming underwater" width="720">

## Find the Brother’s Mask

Start in Clock Town and look for the mysterious stone door inside the Clock
Tower. Its face wobbles as you approach. Beyond it lies the connection to
Peach’s Castle and the Brother’s Mask.

<img src="https://github.com/msmfai/marios-mask/releases/download/v0.9.0/brothers-mask-stone-door-wobble.png" alt="The mysterious stone door wobbling" width="720">

<img src="site/readme-screenshots/brothers-mask-inventory.png" alt="The Brother’s Mask in the inventory" width="720">

With fresh save data, File 1 is named `Link` and begins on Day 1 just after the
opening tutorial. File 2 begins a completely new game. The prepared file is
included for convenience; you can still play the introduction whenever you want.

## Controls and game modes

### Mario controls

These controls apply while wearing the Brother's Mask:

| Control | Action |
|---|---|
| C-Left / Right | Rotate the camera around Mario |
| C-Up / Down | Zoom the camera in or out |
| C-Up, fully zoomed in | First-person view (leave with C-Down, A or B) |
| D-Up | Toggle Enhanced Mode (Classic mode only) |
| D-Left / Down / Right | Use equipped items |
| L | Switch to the original layout (D-pad camera, C-button items) and back; the game remembers it |
| R | Z-target |

Enhanced Mode consumes magic while active and gives Mario his more extreme
movement and strength abilities. Press D-Up again to turn it off. Message boxes
and the ocarina keep their usual buttons in both layouts.

### Game modes

Choose a game mode when you build your ROM:

- **Standard** (default): no Enhanced Mode. Firing Mario from the Bow costs 5
  arrows.
- **Classic**: Enhanced Mode on D-Up. Firing Mario from the Bow costs 1 arrow.
- **Challenge**: coming soon.

## Music and instruments

Signs beyond the Clock Tower’s mysterious door teach two songs. One changes
between Majora’s Mask music and mapped Super Mario 64 compositions; the other
changes the instrument palette. The settings are independent and saved, giving
you four soundtrack combinations.

The soundtrack uses both hand-authored arrangements and automatic instrument
conversions. Arrangements continue to be refined.

## Build your game

You need your own Nintendo 64 ROMs of all three games:

| Game | Supported input |
|---|---|
| Super Mario 64 | NTSC-USA |
| Majora’s Mask | NTSC-USA |
| Ocarina of Time | NTSC revision 1.0, 1.1 or 1.2 |

1. **[Open the browser builder](https://msmfai.github.io/marios-mask/)** or
   [download a standalone builder](https://github.com/msmfai/marios-mask/releases/latest).
2. Select your three ROMs.
3. Choose **Prerelease** for both worlds, or **Lite** for Mario in Termina.
4. Choose a frame rate, game mode and Mario’s appearance, then build your ROM.
5. Open the resulting `Marios-Mask.z64` in an N64 emulator or use a compatible flash cart.

Raw `.z64`, `.v64` and `.n64` files are supported, as are `.zip` and `.gz`
archives. All processing stays on your device.

### Standalone builders

Download the package for your device from the
[latest release’s Assets](https://github.com/msmfai/marios-mask/releases/latest):

| Platform | Package |
|---|---|
| Windows | `MariosMaskBuilder-windows-x86_64.zip` |
| macOS — Apple Silicon | `MariosMaskBuilder-macos-apple-silicon.zip` |
| macOS — Intel | `MariosMaskBuilder-macos-intel.zip` |
| Linux — x86-64 | `MariosMaskBuilder-linux-x86_64.tar.gz` |
| Android — 64-bit, Android 8.0+ | `MariosMaskBuilder-android.apk` |
| Offline browser builder | `MariosMaskBuilder-web.html` |

Extract the complete desktop archive before opening the builder. On Mac,
Control-click and choose **Open** if prompted. On Windows, SmartScreen may offer
**More info → Run anyway**. On Android, allow installation from your browser or
file manager when prompted, then open **Mario’s Mask Builder**.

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

## Releases and reporting bugs

Numbered **Beta** releases are the normal download and the version served by the
browser builder. Each release page describes its changes and validation.
**Experimental** releases are separate development snapshots, marked as
pre-releases on GitHub; they may include changes that have not been playtested.

The **Prerelease edition** and **experimental release channel** are different
choices: the normal numbered release already contains the full SM64 edition.

When [reporting a bug](https://github.com/msmfai/marios-mask/issues/new/choose),
include the release version, edition, frame rate, game mode, character, location
and emulator or hardware. Steps, screenshots and short videos help. Keep your
ROM files private.

## About this repository

This repository contains the builder and public project information, not a
playable ROM. The [documented recipe format](patcher/recipe/FORMAT.md) combines
the three game files locally; game content is read from those inputs.
The builder is free software under [GPL-3.0](LICENSE).

Mario’s Mask is a human-led project. Documentation is maintained with AI
assistance and may lag behind changes; the latest release notes describe what
shipped in that version.

## A request for video creators

If you make a video about Mario's Mask, please include a link to this GitHub
repository in the video description and give a shoutout to the **Augmented
Nonsense** YouTube channel. Thank you for helping people find the project and
its creator.

<p align="center">
  <img src="assets/juno-logo.png" alt="Juno logo" width="720">
</p>
