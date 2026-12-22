# IosProgress

A wait as a bar: its `label` over a 4-point track, filled to `value` (0 to 1), or moving when the length is unknown.

**In the code:** iOS: `IosProgress` (`apps/bae-ios/bae/Modules/IosComponents/IosProgress.swift`), which follows its call's stream of steps (a `LatestSource`): a UIKit view reads the latest step's words (`label`) and share done (`value`) on each display frame, and VoiceOver reads them. `IosProgressContainer` shows what waits, such as a spinner, until the call runs a step.
