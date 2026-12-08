# Mario's Mask Beta 1.5.1

## About this release

A new controller layout, Mario's first-person view is back, and a second controller gives Mario an analogue camera.

## New controller layout

The camera is on the C-buttons and the items are on the D-pad (#106):

- **C-Left / C-Right** turn the camera. **C-Up / C-Down** zoom it in and out.
- **C-Up when fully zoomed in** gives a first-person view. Mario has Super Mario 64's own: look around with the stick, and leave with C-Down, A or B. Looking up at the sun in the castle lobby takes him to the Tower of the Wing Cap again (10 stars or more).
- **D-Left / D-Down / D-Right** use the equipped items. **D-Up** turns Enhanced Mode on and off (Classic mode).
- **L** switches to the original layout (camera on the D-pad, items on the C-buttons) and back, with a sound. The game remembers your choice.

Message boxes and the ocarina keep their usual buttons in both layouts. The minimap is always shown, since L no longer toggles it.

## Analogue camera

With a second controller plugged in, moving its stick gives Mario an analogue camera: Puppy Camera 2 by Fazana, from HackerSM64. Press any camera button on the first controller to go back to the normal camera.

## Standard is the default mode

The builders now start on **Standard** mode. Choose **Classic** for Enhanced Mode on D-Up and one-arrow Bow shots.

## Fixed

- **Thawing the frozen Goron Elder no longer crashes the game at 30 fps,** with hot spring water or a fire arrow, as Mario or as Goron Link. Thanks to the player who reported it.
- **Cutscene sounds play on time at 30 fps.** In Skull Kid's scenes, Tatl and Tael's, the Ocarina falling from the Clock Tower and the ending, many sounds and music cues played early.

## Get the game

Use the [web patcher](https://msmfai.github.io/marios-mask/) or a downloadable builder with your own ROMs and choose an edition and a frame rate. All processing happens locally on your device. Download `MariosMaskBuilder-web.html` below for the same patcher offline.

Bring your own NTSC Nintendo 64 ROMs for Super Mario 64, Majora's Mask, and Ocarina of Time (any NTSC revision of Ocarina of Time).

## Downloads

| Platform | Asset |
|---|---|
| Browser / offline HTML | `MariosMaskBuilder-web.html` |
| Windows | `MariosMaskBuilder-windows-x86_64.zip` |
| Mac with Apple Silicon | `MariosMaskBuilder-macos-apple-silicon.zip` |
| Intel Mac | `MariosMaskBuilder-macos-intel.zip` |
| Linux | `MariosMaskBuilder-linux-x86_64.tar.gz` |
| Android | `MariosMaskBuilder-android.apk` |

Every builder offers Lite and Prerelease at 20 and 30 fps.

## Known issues

- The Prerelease edition can still have game-breaking bugs, especially at 30 fps.
- A shaking view near the snowman's head has been reported on Project64 (#88). We have not been able to reproduce it.
