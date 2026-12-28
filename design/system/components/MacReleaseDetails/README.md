# MacReleaseDetails

The Details sheet's content, drawn in a large `MacSheet` 1100pt wide, in two columns 24pt apart, with 24pt around them: the content starts level with the top of Done, which is in the sheet's top right corner.

**Left column, 300pt wide:** the cover at 300pt, an image that VoiceOver reads as "Cover", then the links that describe the release (`catalogs`, comma-separated, listed in the order the caller gives), drawn by `MacSiteLinks`, and, when the release shows data from Discogs (`discogsNotice`), `MacDiscogsDataNotice` last.

**Right column:** the album page's own head with no buttons (`MacAlbumHeader` with `noActions`), 8pt lower than Done's top: the title, "artist · year", and the release's three lines in detail type, 2pt apart (`release`, "label|value" entries separated by semicolons: the edition line from label, catalog number and country, the copy line from medium and length, and the audio line). The released year is the head's year. Under the head, the credits in the spec's order, each section left out when it has nothing in it:

- **Musicians** (`musicians`, "name|instrument|tracks" entries): tiles packed from the left at their own widths, 24pt apart and 12pt between rows. Each tile is a 56pt round picture, the name, the instrument in detail type and, when the credit covers only some tracks, the tracks in fine type (10pt), the text centred on the picture.
- **Works** (`works`, "title|writers|tracks" entries, the writers joined by " and ", an entry starting with "+" a part of the work above it), **Production** (`production`) and **Other** (`other`), both "name|role|tracks" entries: stacked rows on one grid of three columns (160pt, 240pt, then the tracks), 32pt between columns and 3pt above and below each row (`space-row`), with no pictures and no rules. Production and Other read the role, the name, the tracks. A work reads the work, "by" and its writers, then its track; its parts are indented under it, each with its track.

The tracks are left out when a credit covers every track ("Tracks 1, 3, and 7", "Tracks 1 to 6", "Track 10"). Every name, work and writer opens its page and is in the accent, the album's artist in the head included, and roles, instruments and tracks are grey. `hover` draws the named link underlined, as it is under the pointer. The sheet lists no files.

`page` draws the same two columns as the page of an album the library lacks, inside `MacLibraryPage`: no Done and no padding of its own, the head takes `notInLibrary` and `plain` (an artist the library has no page for, drawn as text), and the album's tracks (the children) go between the head and the credits.

**In the code:** macOS: `MacReleaseDetails` (`apps/bae-macos/bae/Modules/AlbumPage/MacReleaseDetails.swift`) draws the sheet and `MacDetailsCredits` its credits; `MacReleaseDetailsContainer` follows the release's live read and passes it to `MacReleaseDetails`.
