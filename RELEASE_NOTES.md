# Mario's Mask Beta 1.4.0

## About this release

The game is now basically stable, so this release begins locking in the structure of the code base and clearing out artefacts left by AI-assisted development. We intend to open source the project soon. The documentation, the README included, will soon be rewritten entirely by hand: the game no longer changes fast enough for quick AI-written updates to be worth their lower quality.

## Fixed

All in the Prerelease edition (the Super Mario 64 levels).

- **Hoot the owl in Whomp's Fortress works.** His face draws again, and Mario grabs him where he flies instead of being pushed into a wall. Link can hookshot the owl once he is awake and hang below him, steering him with the stick as Mario does, with Super Mario 64's owl camera. His first line now plays once. (#102)
- **The snowball in Snowman's Lost His Head (Cool, Cool Mountain) talks and rolls,** so the star can be won, by Mario and by Link. (#108)
- **Castle doors open only from close by,** at Super Mario 64's reach. They could be opened from much too far away. (#110)
- **Link jumps automatically at the river's edge in the Cavern of the Metal Cap** again, as he did before the course was imported whole. (#109)

The castle Toads talk once each visit, as in Super Mario 64: walk away and come back to talk again (#107).

Every builder now describes the Prerelease edition plainly as a playtest build.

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
