# IosLibraryRow

One row of a plain library list, one button that opens what it names, as VoiceOver reads it: its words joined. It is Search's albums, artists and works, the artist and composer lists, the artist, composer and work pages' rows, the Playlists list and the Storage screen's releases. Its cover (`art` names the album it shows, the title's own otherwise; `covers` a playlist's picture), its `title` over its `subtitle`, and `trailing` at its end. `round` draws the cover as a person's round picture, as the artist and composer lists do, `noArt` drops the cover, `part` sets the row in from its work's row, as a movement under its work, and `missing` draws the placeholder cover. `still` draws a row that opens nothing, as the head of an artist's, composer's or work's page is: no button, its words plain text. A hairline divides one row from the next. A track's row is `IosTrackRow`.

**In the code:** iOS: `IosLibraryRow` (`bae-ios/bae/bae/Components/IosLibraryRow.swift`).
