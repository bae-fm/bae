# Artwork

A cover, an artist's picture or a composer's. Boards give each title its own stand-in colors, so a page reads like a library. `missing` is a release or person with no image: a plain tile in `missing-art` with no glyph, as both apps draw it. A cover still loading looks the same. `ring` draws the open album tile's accent ring around the cover. `shadow` draws the Mac's cover shadow under a tile (`tile`) or the player's cover (`bar`); Android draws no cover shadow, so its screens pass no `shadow` and the shadow rows have no Android shot.

Beside its title, as in a row, a tile, a heading or the player, the picture is decorative and screen readers skip it, as both apps mark it. `label` names one that is itself what the screen shows, such as a gallery's image.

**In the code:** iOS: `Artwork` (`apps/bae-ios/bae/Modules/IosComponents/Artwork.swift`). macOS: `Artwork` (`apps/bae-macos/bae/Modules/MacComponents/Artwork.swift`). Android: `Artwork` (`ui/components/Artwork.kt`). A cover that fails to load shows a tile to tap to retry on both; the preview does not draw that state.
