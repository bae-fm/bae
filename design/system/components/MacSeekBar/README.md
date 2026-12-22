# MacSeekBar

Elapsed, the line, the length. The faint accent is what this device holds of the track; the solid accent is what has played. `held` takes one fraction from 0 to 1, as a number or a string ("0.6"), for a hold from the start to there, or ranges like "0-0.3,0.5-0.6". Any other value fails the board with an error that names the value. No knob; a click jumps.

**In the code:** macOS: `MacSeekBar` (`apps/bae-macos/bae/Modules/MacComponents/MacSeekBar.swift`) over `SeekBarNSView` (`apps/bae-macos/bae/Modules/MacComponents/SeekBarNSView.swift`), held ranges in accent at 0.26.
