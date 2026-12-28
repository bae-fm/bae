# IosTransferLine

A transfer in the Activity sheet: `label` and `count` over a bar filled to `progress` (none: a moving bar). Syncing changes has no count, and its bar has a `progress` while something counts what it moves (`MacTransferLine`). `pausable` ends the line in Pause, or Resume while `paused`; `opens`: the row opens a screen when tapped, with a chevron.

**In the code:** iOS: `IosTransferLine` (`apps/bae-ios/bae/Modules/IosComponents/IosTransferLine.swift`), in the Activity sheet's lines (`apps/bae-ios/bae/Modules/IosLibrary/IosActivityButtonContainer.swift`).
