# MacLibraryRow

One row of a library list on the Mac: Search's albums, artists, composers and works, the artist and composer lists, a composer's page and a work's. A track's row is a `MacTrackRow`. A 44pt cover 12pt from the text; the title over a second line 2pt below; a row with no second line centres its title on the cover, as its ✕ or › is centred; `chip` for a status in the accent after the title (New, on a person a credit adds); `chevron` ends the row in › when clicking it picks what it names; `remove` ends it in a ✕ button that removes the row, which then opens nothing. The row is padded 8pt; the list it sits in lines its headings up with that. `hover` fills it; `selected` tints it while its page is open beside the list; `loading` is the row before it has arrived.

A row that opens something is one button, which VoiceOver names by its title and second line, joined with a comma ("Low Tide Hours, Mara Quill (1992)"), and reads as selected when the row is `selected`; the loading row is that button, off.

On a page rather than in a list, `bleed` lets the hover fill reach 8pt past the text on each side, so the text lines up with the page's headings. `part` indents a work 16pt under its group's heading work; `missing` draws the plain tile of a person or release that has no picture; `top` is the gap above the row, which the page sets per row (1 or 16 before a work).

`notInLibrary` dims the cover and words at `opacity-dimmed`, for an album or a work that a person's page lists and the library lacks. The row opens a page about it, and a screen reader adds Not in your library after its words.

**In the code:** macOS: `MacLibraryRow` (`apps/bae-macos/bae/Modules/LibraryKit/MacLibraryRow.swift`); `MacLibraryRowButton` is the row that opens something, owning its hover. Its shots are `mac.component.library-row.<state>` (`apps/bae-macos/bae/TestModules/baeShots/Components/MacLibraryRow.swift`).
