# MacAlbumPanel

The album opened in the grid, in a panel under its row: the 340pt cover (opens the gallery), title, then the artist and year on one line, the release picker when there are several, why this Mac can't play it when it can't, Play, Details and the album's menu with the person's rating after it, then the tracks, and under them the Discogs data notice (`MacDiscogsDataNotice`) when the release shows data from Discogs (`discogsNotice`). Close in the corner. Everything else about the release, its catalogs, files, credits and works, is in the Details sheet, and so are its edition, copy and audio lines, unless Appearance's Detail is More: then `lines` gives the edition and copy lines under the artist and year.

The panel draws its head with `MacAlbumHeader`, which takes the same props: `releases` and `release` for `MacReleasePicker`, `options`, `optionsOpen` and `highlighted` for the album's ⋯ (`MacMoreMenu`), and `rating` (0 while the person has not rated it), drawn read-only after the ⋯ as "4 ★", and `ratingSystem`, which draws it as a heart under Heart or not at all under None. A board gives the album's tracks as children.

**In the code:** macOS: `MacAlbumPanel` (`apps/bae-macos/bae/Modules/AlbumPage/MacAlbumPanel.swift`) inside `AlbumDetailView`.
