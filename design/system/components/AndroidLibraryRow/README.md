# AndroidLibraryRow

One row of a library list: picture, title, second line, and a track's duration at the end. A row with a picture keeps its height when the second line is empty, with the title centred, and a row without one is then shorter. Search's results, the artist and composer lists, the composer and work pages' rows, and the musicians in an album page's credits all draw it. `noArt` for a track or a credit, which have no picture; `missing` for an artist or composer with no picture, a plain tile. `part` indents a work 16dp under its group's heading work; `inset` is the composer and work pages' rows, whose text sits 16dp further in, in a taller row. `round` draws the picture round, as a person's; `accent` draws the title in the accent, and `link` makes it a link, as a musician's name in an album page's credits, which opens their page.

`notInLibrary` dims the cover and words at `opacity-dimmed`, for an album or a work that a person's page lists and the library lacks. The row opens a page about it, and a screen reader adds Not in your library after its words.

**In the code:** Android: `AndroidLibraryRow` (`ui/components/AndroidLibraryRow.kt`), in the artist, composer and playlist lists, the search results, and the artist, composer and work pages.
