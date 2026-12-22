# MacArtistGroupHeading

Heads an artist's albums when the grid is grouped by artist, across the whole row: the artist's picture, as the artist list draws it (44pt, with the artwork corner), 12pt from the name. The heading is a button that opens the artist, and VoiceOver reads it as one button named by the artist. The picture lines up with the covers below it. `noImage`: an artist with no picture shows the missing artwork.

`pinned`: the strip the grid keeps under the Library's heading while that artist's albums scroll, as the phones' pinned headings do: the picture at 24pt and the name in the strong type, with a hairline under the strip and no count. Like the full heading it is a button that opens the artist; the full heading's place in the grid is unchanged.

**In the code:** macOS: `MacArtistGroupHeading` (`apps/bae-macos/bae/Modules/AlbumGrid/MacArtistGroupHeading.swift`), which `MacAlbumGrid` draws when grouped.
