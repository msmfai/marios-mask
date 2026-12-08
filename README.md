# Mario's Mask

> [!IMPORTANT]
> ### Compile the latest release in your browser
> **[Open the Mario's Mask web patcher →](https://msmfai.github.io/marios-mask/)**
>
> This is the web version of the official patcher. Choose your legally obtained
> ROMs and it will build the latest Mario's Mask release locally in your browser,
> ready to download. Your ROMs are never uploaded.

**Play *Majora's Mask* as Mario.**

![Mario waving on Great Bay Coast](site/hero.png)

Mario's Mask brings Mario's movement, attacks, voice, animations, and playful
physics from *Super Mario 64* into the world and adventure of *Majora's Mask*.
Termina, its story, three-day cycle, quests, dungeons, and characters remain at
the heart of the game—you explore them with a very different hero.

**[Download the standalone builder](https://github.com/msmfai/marios-mask/releases/latest)**

## Find the Brother's Mask

Find the mysterious stone door inside the Clock Tower. Its face wobbles as you
approach.

![The mysterious stone door wobbling](https://github.com/msmfai/marios-mask/releases/download/v0.9.0/brothers-mask-stone-door-wobble.png)

![Beyond the mysterious door](https://github.com/msmfai/marios-mask/releases/download/v0.9.0/peaches-castle.png)

![The Brother's Mask in the inventory](site/readme-screenshots/brothers-mask-inventory.png)

With fresh save data, File 1 is named `Link` and begins on Day 1 just after the
opening tutorial. File 2 begins a completely new game. The prepared file is
included for convenience—you can still play the introduction whenever you want.

## Move through Termina like Mario

Mario can run, punch, kick, crouch, crawl, swim, climb ledges, long-jump,
side-flip, triple-jump, wall-jump, and ground-pound. His momentum, aerial
control, rebounds, falls, voice, and animation make familiar places feel new and
open unexpected routes through them.

Movement is adapted to *Majora's Mask* rather than pasted into it unchanged.
Mario respects the world's walls, floors, voids, water, hazards, moving actors,
and scene transitions while retaining the expressive movement that defines
*Super Mario 64*.

![Mario swimming underwater](site/readme-screenshots/mario-swimming.png)

Mario's camera has three zoom levels, including a close native-style view. His
magic ability opens up exaggerated movement, wall climbing, and the strength to
move or break heavy obstacles.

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

## Discover a classic power-up

A classic power-up is hidden somewhere in Termina. Its movement, appearance,
music, and timer follow Mario across the places where its power remains active.

Mario can also glide with a carried Cucco, climb the Great Bay Turtle's shell,
deflect attacks with a punch, and find other traversal routes designed around
his abilities.

## Change the music

Signs beyond the mysterious door teach two secret songs. One switches between
*Majora's Mask* music and mapped *Super Mario 64* compositions. The other
switches the instrument palette. The settings are independent, giving each save
file four persistent soundtrack configurations.

Mario's Mask uses a mixture of hand-authored arrangements and automatic instrument
conversions. More arrangements will be refined as development continues.

## Fight the creatures of Majora's Mask

Mario has specific interaction logic for the full catalogue of enemies and
bosses. They keep their original attack patterns and hitboxes, while Mario
responds with appropriate stomps, rebounds, punches, knockback, damage,
invulnerability, grabs, burning, freezing, or other Mario-style behavior.

![Mario caught in Dinolfos fire breath](https://github.com/msmfai/marios-mask/releases/download/v0.8.0/fire-breath.png)

Fire can send Mario running with smoke trailing behind him. Ice traps him in a
block. Underwater, air drains his health and surfacing restores it a little at a
time. When Mario loses his last heart, his own defeat sequence replaces Link's.

This is still a beta, so unusual encounters and scripted fights may need more
play-testing.

## Use the world and its items

Mario can open Termina's doors, talk to its characters, collect rewards, activate
switches, open chests, pick up and throw objects, and carry creatures such as
Cuccos. Handle-operated and automatic doors preserve their different behavior
while using Mario-appropriate movement.

![Mario using a bomb](site/readme-screenshots/mario-bomb.png)

Usable items are adapted to Mario's controls. Bombs and other throwables can be
carried and thrown. The bow and Hookshot fire in the direction Mario faces, with
a deliberately physical recoil. Native item sounds remain alongside Mario's
reactions.

Mario can play songs and participate in the conversations and quest systems
needed to continue the adventure. Where the original game expects Link's form,
the mod aims to provide a Mario-compatible route without changing how ordinary
Link plays.

## Build your game

Bring your own USA Nintendo 64 versions of *Super Mario 64* and *Majora's Mask*,
plus any NTSC Nintendo 64 revision of *Ocarina of Time*. The builder combines
them locally on your computer.

The simplest option is the **[browser builder](https://msmfai.github.io/marios-mask/)**.
Choose your three ROMs, an edition and a frame rate, then build and download the
patched ROM. The files never leave your device.

- **Lite** is Mario in Termina: the contained, stable game. Peach's Castle
  stays shut and there are no stars.
- **Prerelease** adds the whole Super Mario 64 game through Peach's Castle. It
  is a playtest build: expect bugs.
- **20 fps** is recommended on a real N64. **30 fps** is experimental.

Alternatively, use the standalone builder:

1. [Open the latest release](https://github.com/msmfai/marios-mask/releases/latest).
2. Under **Assets**, download **MariosMaskBuilder** for Windows, macOS, Linux,
   or Android.
3. Extract it and open **MariosMaskBuilder**.
4. Choose all three game files, an edition, a frame rate and where to save the
   result.
5. Click **Build Mario's Mask**.
6. Open the new `Marios-Mask.z64` in an N64 emulator or flash cart.

Raw `.z64`, `.v64`, and `.n64` files work, as do `.zip` and `.gz` archives.

For an offline copy of the browser interface, download
`MariosMaskBuilder-web.html` from the latest release and open it directly.

Having trouble opening the builder?

- **Android:** Download `MariosMaskBuilder-android.apk`, allow installation from
  your browser or file manager when Android asks, then open **Mario's Mask
  Builder**. Android 8.0 or newer on a 64-bit device is required.
- **Mac:** Control-click it, choose **Open**, then choose **Open** again.
- **Windows:** Choose **More info**, then **Run anyway** if SmartScreen appears.
- **Linux:** Extract the whole archive before opening it.

Found a bug? [Tell us what happened](https://github.com/msmfai/marios-mask/issues/new/choose)
and keep all three game files private.

## About the builder

Mario's Mask is free software under [GPL-3.0](LICENSE). This repository contains
the standalone builder, not a playable game. Its documented
[three-input recipe format](patcher/recipe/FORMAT.md) builds locally from the
three files you select. Nintendo-derived content is read from those files; it is
not embedded in the builder.

## Stable and experimental releases

Mario's Mask is in beta. Releases come in two separate channels:

- **Stable** releases (for example `Beta 0.1.0`, tagged `beta-v0.1.0`) are
  QA'd: each one passes the full gameplay, memory and reconstruction checks
  before it is published. The latest stable release is the one shown at the top
  of the Releases page and the one the web builder uses. Start here.
- **Experimental** releases (tagged `experimental-DATE-COMMIT`) are published as
  new features land, without testing or QA. They are marked as pre-releases, may
  be broken in ways a stable release is not, and only the most recent few are
  kept. Use them to try new features early, and keep save states as you play.

Features, controls and balance may still change between versions. Please
include the exact release name when reporting a bug.

> [!NOTE]
> Because the mod changes quickly, the README and release notes are
> machine-generated directly from the code to ensure they stay up to date.
>
> Rest assured, this is a human-led project.

## A request for video creators

If you make a video about Mario's Mask, please include a link to this GitHub
repository in the video description and give a shoutout to the **Augmented
Nonsense** YouTube channel. Thank you for helping people find the project and
its creator.

<p align="center">
  <img src="assets/juno-logo.png" alt="Juno logo" width="720">
</p>
