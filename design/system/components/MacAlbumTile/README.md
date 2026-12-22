# MacAlbumTile

Cover, title, artists, year (the year line holds its height when empty). With no `artist`, the tile draws no artists line, and the year sits under the title: under an artist's group, a tile whose only credit is that artist has no artists line. `hover` shows the options button on the cover; `open` rings the cover while its detail is open below the row; `selected` for a multiple selection.

The options button is a `MacMoreMenu` with `overlay`, labelled Album options. Without `hover` the tile draws no button, and a screen reader still reads one of that name over the cover, after the words.

`unplayable`: when only another device holds the album's files, the cover and words show dimmed at `opacity-dimmed`, and the tile still opens the album.

**In the code:** macOS: `MacAlbumTile` (`apps/bae-macos/bae/Modules/AlbumGrid/MacAlbumTile.swift`), an AppKit view of layers that takes these props in `MacAlbumTile.Props`. The grid keeps one overlay `MacMoreMenu` (`AlbumGridMoreMenu`) and lends it to the tile whose `hover` it sets, which shows it as the round ⋯ at its cover's top right.
