# IosTrackCredits

A track's credits, the sheet that the Credits item of the track's menu opens (`IosSheet`, with Done): the track's title in the sheet's bar and its number under the bar ("Track 4", `position`), then the work the track performs, with its composers (`works`), then the Musicians and Production credits that cover the track (`musicians`, `production`), each as `IosReleaseDetails` takes them. It has no Other section and no tracks column. A section with nothing in it is left out.

**In the code:** iOS: `IosTrackCredits` (`apps/bae-ios/bae/Modules/IosComponents/IosTrackCredits.swift`).
