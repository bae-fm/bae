# IosProgressRing

The progress ring at 20 points: it fills clockwise from the top in the accent over a hairline, with round ends, as far as `value` (0 to 1), or turns a quarter arc (`turns`), in eight steps with reduced motion. The Activity button's ring and the lightbox's wait for a picture, where `stage` draws it in the dark colours. VoiceOver reads nothing for it; what surrounds it names it, as a board does with `label`, and `off` marks it off, in a row that is off.

**In the code:** iOS: `IosProgressRing` (`apps/bae-ios/bae/Modules/IosComponents/IosProgressRing.swift`), with the layers of `ProgressRingLayers` (`apps/BaeKit/Sources/BaeKitStore/ProgressRingLayers.swift`).
