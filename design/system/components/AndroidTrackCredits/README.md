# AndroidTrackCredits

A track's credits, the sheet that the Credits item of the track's menu opens: the track's title with its number under it ("Track 4", `position`), then the work the track performs, with its composers (`works`), then the Musicians and Production credits that cover the track (`musicians`, `production`), each as `AndroidReleaseDetails` takes them. It has no Other section and no tracks column. A section with nothing in it is left out. `top` sets where the sheet starts, as `AndroidSheet` does.

**In the code:** Android: `AndroidTrackCredits` (`ui/credits/AndroidAlbumTrackCredits.kt`), in the `AndroidAlbumTrackCredits` sheet.
