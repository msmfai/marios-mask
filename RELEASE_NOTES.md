# Mario's Mask Beta 1.8.0

## Changes

- Peach's Castle's mirror now reflects the player, Tatl and held equipment.
- Buy a Vanish Cap from Toad for a chance at a new perspective.
- Castle transition doors now place you on the playable side of the destination.
- Tick Tock Clock now selects its speed from the minute hand when you enter, and its wall pushers move in the correct direction.

## Downloads

Build locally in your browser at https://msmfai.github.io/marios-mask/ or download a builder below. Each builder offers Lite and Prerelease editions at 20 or 30 fps and requires your own supported game ROMs.

- Android: `MariosMaskBuilder-android.apk`
- Linux: `MariosMaskBuilder-linux-x86_64.tar.gz`
- Apple Silicon Mac: `MariosMaskBuilder-macos-apple-silicon.zip`
- Intel Mac: `MariosMaskBuilder-macos-intel.zip`
- Windows: `MariosMaskBuilder-windows-x86_64.zip`
- Standalone browser builder: `MariosMaskBuilder-web.html`

## Validation

The gameplay and memory checks completed during release preparation. The final correction was manually verified, including persistence after restarting; those broader suites were not repeated after that correction. All four final release variants were built and boot-checked. Builder reconstruction and package checks verify the distributed output against the release ROMs.

## Known issues

- The Prerelease edition can still have game-breaking bugs, especially at 30 fps.
- A shaking view near the snowman's head has been reported on Project64 (#88). We have not been able to reproduce it.
