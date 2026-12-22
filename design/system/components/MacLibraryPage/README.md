# MacLibraryPage

A person's or a work's page as the Library shows it: a card with the panel radius on the surface color, on the window's background, inset from the window's edges, its content padded by `space-section`.

- Opened in place, from Details, the album page, search or another page, the card fills the Library's capped column at full width, under the Library's heading, which then holds Back alone (`MacLibraryHeading` with `back` and no `view`).
- Beside the Artists or Composers list (`besideList`), the card is `MacBrowseSplit`'s page, with no rule between it and the list.

**In the code:** macOS: `MacLibraryPage` (`apps/bae-macos/bae/Modules/LibraryBrowse/MacLibraryPage.swift`), drawn by `MacBrowseSplit` beside a list and by `LibraryView` in place.
