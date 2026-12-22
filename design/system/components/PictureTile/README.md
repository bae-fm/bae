# PictureTile

One picture of a person, as the kept pictures, the pictures sheet and the viewer draw it: a square tile of the picture 72 points across, or round with `round`. `main` puts the Main chip on the picture the person's page shows, `chip` another chip (Kept, From this Mac), `platform` `ios` or `android` sets the chip in that platform's chip type, `selected` rings the tile in the accent, and `label` makes the tile a button that VoiceOver reads by that name, with its chip inside it, as the pictures sheet draws its tiles (a click picks the picture).

On Android the person editor shows round tiles, and the main picture's tile has the ring as well as the Main chip. The Android pictures screen shows square tiles and marks a source picture kept in the library with a Kept chip.

**In the code:** macOS uses `PictureTile` (`apps/bae-macos/bae/Modules/MacComponents/PictureTile.swift`) in `MacKeptPictures`; iOS uses `PictureTile` (`apps/bae-ios/bae/Modules/IosComponents/PictureTile.swift`) in `IosKeptPictures` and `IosPictureSections`. Android: `PictureTile` (`ui/library/PictureTile.kt`).
