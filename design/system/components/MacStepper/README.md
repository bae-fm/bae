# MacStepper

The system stepper: an up and a down arrow in a small rounded box, beside the count it changes, named by what it counts (`label`, Number of CD). The release editor's Media row draws one after each carrier's ×count. The count (`value`) runs from 1 to 99, and the arrow that would leave that range is disabled. `off` disables the stepper and dims it, as while the release editor reads a file.

**In the code:** macOS: `MacStepper` (`apps/bae-macos/bae/Modules/MacComponents/MacStepper.swift`), SwiftUI's `Stepper` with its label hidden, in `MediumCountRow` (`apps/bae-macos/bae/Modules/ReleaseEditing/MediaCountsEditor.swift`).
