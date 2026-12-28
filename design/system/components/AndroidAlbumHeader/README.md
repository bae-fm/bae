# AndroidAlbumHeader

Tops the album page, stacked and centred so its buttons never move with the title's length: the 240dp cover (opens the gallery when there is one), then the title, then the artist and the album's year on one line (" · " between them), both in secondary text. When the person has rated the album, the line ends in the rating read-only, the number and one star in the accent (`rating`, "1992 4 ★"); an unrated album shows nothing there (decision #1219). `ratingSystem` is the library's system for albums: `heart` ends the line in one filled heart at three stars or more and nothing below, and `none` shows no rating.

When the album holds more than one release, `release` names the release shown, as an outlined button with the down arrow after the year; it opens an `AndroidSheet` titled Release that lists the album's releases as menu items, the shown one checked, and closes when the person picks one. It wraps under the line, centred, when the line is long.

Under them Play (the children) spans the page's 16dp column. There is no Details button: the release's details are under the tracks (`AndroidReleaseDetails`). The album's other actions are the items of the ⋮ in the top bar (`AndroidDetailScreen` `menu`).

`unplayable`: when only another device holds them, the words Not on this device stand in place of Play, with an info button (Show where it is) that opens a sheet naming the device.

`notInLibrary`: the library lacks the album, on the page a person's page opens for it, so the cover opens no gallery and the words Not in your library stand where Play stood. Once the library holds the album, the text button View in library takes their place and opens it.

**In the code:** `AndroidAlbumPage` draws `AndroidAlbumHeader` from `ui/albumpage/AndroidAlbumHeader.kt`, and `AndroidLibraryLackedAlbum` draws `AndroidLackedAlbumHeader` from the same file.
