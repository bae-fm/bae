# IosLibraryRow

One row of a plain library list, one button that opens what it names, as VoiceOver reads it: its words joined. It is Search's albums, artists and works, the artist and composer lists, the artist, composer and work pages' rows, the Playlists list, the Storage screen's releases and the musicians in an album page's credits. Its cover (`art` names the album it shows, the title's own otherwise; `covers` a playlist's picture), its `title` over its `subtitle`, and `trailing` at its end. `round` draws the cover as a person's round picture, as the artist and composer lists do, `noArt` drops the cover, `part` sets the row in from its work's row, as a movement under its work, and `missing` draws the placeholder cover. `still` draws a row that opens nothing, as the head of an artist's, composer's or work's page is: no button, its words plain text. `accent` draws the title in the accent, as a musician's name in an album page's credits, which opens their page. No line divides one row from the next. A track's row is `IosTrackRow`.

`notInLibrary` dims the cover and words at `opacity-dimmed`, for an album or a work that a person's page lists and the library lacks. The row opens a page about it, and a screen reader adds Not in your library after its words.

**In the code:** iOS: `IosLibraryRow` (`apps/bae-ios/bae/Modules/IosComponents/IosLibraryRow.swift`).
