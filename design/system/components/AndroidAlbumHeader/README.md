# AndroidAlbumHeader

Tops the album page: the 150pt cover (opens the gallery when there is one), then the title (up to two lines), the artist and the album's year, each on its own line. When the person has rated the album, its year line ends in the rating read-only, the number and one star in the accent (`rating`, "1992 4 ★"); an unrated album shows nothing there (decision #1219). `ratingSystem` is the library's system for albums: `heart` ends the line in one filled heart at three stars or more and nothing below, and `none` shows no rating.

The actions are under the text, beside the cover, with their bottom edge on the cover's, also when the title takes two lines: Play (the children) and Details, an outlined button that opens the Details page (`AndroidReleaseDetails`), which holds what the head no longer shows: the release's label, catalog number, country, year, medium, length and audio, its catalogs' links, its files and its credits. The album's other actions are the items of the ⋮ in the top bar (`AndroidDetailScreen` `menu`).

`unplayable`: when only another device holds them, the words Not on this device stand in place of Play, with an info button (Show where it is) that opens a sheet naming the device.

**In the code:** `AlbumDetailScreen` draws `AndroidAlbumHeader` from `ui/albumdetail/AndroidAlbumHeader.kt`.
