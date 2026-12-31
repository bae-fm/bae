# IosRestoreCode

The library's restore code in the Sync settings, as AndroidRestoreCode on iOS: the code in a list, hidden but for its ends until the person shows it (`shown`), with Show code (Hide once shown), Copy and Print as rows under it, and what the code is for in the note under the list. `s3` adds that an S3 library also needs its key. `keptOn` names the computer that keeps the library, and the note then says what the code cannot do without it. The masked code reads as a picture, *Restore code, partly hidden*, and the shown code reads as its groups.

**In the code:** iOS: `IosRestoreCode` (`apps/bae-ios/bae/Modules/IosComponents/IosRestoreCode.swift`), which `IosRestoreCodeContainer` fills with the code core makes; VoiceOver reads the masked code as a picture, *Restore code, partly hidden*, and the shown code as its groups.
