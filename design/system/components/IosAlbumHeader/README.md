# IosAlbumHeader

The album page's head, stacked and centred so its buttons never move with the title's length: the 240-point cover, which opens the gallery, then the title, then the artist and the year on one line (" · " between them), both in secondary text, with the rating after them (`rating`, `ratingSystem`). When the album holds more than one release, `release` names the release shown, as a tinted pop-up button with the up-down chevron after the year; it opens the menu of the album's releases, and wraps under the line, centred, when the line is long. Under them Play (the children, a `large` `IosButton`) spans the page at a field's height. There is no Details button: the release's details are under the tracks (`IosReleaseDetails`). The album's other actions are in the bar's More menu. `noCover` draws the placeholder cover. `unplayable`: only another device holds the files, so Not on this device and the button that names the device stand where Play stood.

`notInLibrary`: the library lacks the album, on the page a person's page opens for it, so the cover opens no gallery and the words Not in your library stand where Play stood. Once the library holds the album, the link View in library takes their place and opens it.

**In the code:** iOS: `IosAlbumHeader` (`apps/bae-ios/bae/Modules/IosComponents/IosAlbumHeader.swift`).
