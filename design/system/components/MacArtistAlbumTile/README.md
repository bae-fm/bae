# MacArtistAlbumTile

An album on an artist's page: cover, title, year, as one button that opens the album, named by its title and year. Smaller than the library's tile, on a grid of 140pt and up, 12pt apart.

`unplayable`: when only another device holds the album's files, the cover and words show dimmed at `opacity-dimmed`, and the tile still opens the album.

`notInLibrary`: when a person's page lists an album that the library lacks, the cover and words show dimmed the same way, a screen reader adds Not in your library after the title and year, and the tile opens a page about the album.

**In the code:** macOS: `MacArtistAlbumTile` (`apps/bae-macos/bae/Modules/LibraryBrowse/MacArtistAlbumTile.swift`) in `MacArtistAlbumGrid`.
