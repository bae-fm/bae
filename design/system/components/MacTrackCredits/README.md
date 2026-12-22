# MacTrackCredits

A track's credits, the popover that the Credits item of the track's menu opens, 420pt wide, placed as `MacPopover` is (`top` or `bottom`, `right`, `arrow`). Its head is the track's title with its number under it ("Track 4", `position`). Under the head come the work the track performs, with its composers (`works`), then the Musicians and Production credits that cover the track (`musicians`, `production`), each as `MacReleaseDetails` takes them. It has no Other section and no tracks column. A section with nothing in it is left out.

**In the code:** macOS: `MacTrackCredits` (`apps/bae-macos/bae/Modules/LibraryKit/AlbumTracks/MacTrackCredits.swift`), in the popover a track row opens (`TrackRowView` and `ListedTrackMenu`).
