# IosActivityButton

The Activity button in a library screen's bar, by what the sync queue does (`state`): moving shows a progress ring (`IosProgressRing`), while bae moves files or downloads metadata, filled as far as `progress` (0 to 1), the share of the first moving line in Activity, or turning its arc without one, attention shows the warning mark, and paused shows pause. `attention` adds the warning mark beside the ring or the pause while a problem needs the person, as the Android button draws them together. With nothing moving, held or wrong there is no button. The exception is metadata that waits while Activity is open: the button stays, with the pause symbol, until the person closes Activity.

**In the code:** iOS: `IosActivityButton` (`apps/bae-ios/bae/Modules/IosComponents/IosActivityButton.swift`), in the library screen's bar (`apps/bae-ios/bae/Modules/IosLibrary/IosActivityButtonContainer.swift`).
