# MacAlbumHeader

The open album's head, beside its cover, from the top:

- the title, then the artist and the year on one line, "artist · year", the dot and the year in tertiary text. Each artist the album credits is a link in the accent that opens their page in the Library in place of the album, and the joins between artists are plain text; `hover` names the artist drawn underlined, as under the pointer;
- the release's lines under it when given (`lines`, entries separated by semicolons): the edition, copy and audio lines, in detail type and 2pt apart, as the Details sheet shows them;
- the release picker (`MacReleasePicker`), when the album has more than one release (`releases`, with `release` the one showing);
- when only another device holds the files (`unplayable`, the device), the words Not on this device in place of Play, whose `MacHelpTag` names the device (`unplayableHover` draws it showing);
- Play, Details and the album's ⋯ (`MacMoreMenu`, boxed; `noActions` leaves all of them out, as the Details sheet draws the head), whose menu holds `options`; `optionsOpen` draws it open, `highlighted` the item under the pointer. Details opens the release's Details sheet (`MacReleaseDetails`), which draws this head again with the release's lines, over the credits, beside the cover and the catalogs' links;
- after the ⋯, the person's own rating when they have rated the album: the number and one star in the accent, read-only (`rating`, "4 ★", decisions #1219 and #1233). `ratingSystem` is the library's system for albums: `heart` draws one filled heart there at three stars or more and nothing below, and `none` draws nothing.

`notInLibrary`: the library lacks the album, on the page a person's page opens for it, so the words Not in your library stand where the actions would be.

Rating, and every other action beyond Play and Details, is an item of the ⋯ menu: Rate opens a submenu (decision #1217).

**In the code:** macOS: `MacAlbumHeader` (`apps/bae-macos/bae/Modules/AlbumPage/MacAlbumHeader.swift`) inside `MacAlbumPanel`. The Details sheet draws the same `MacAlbumHeader` with the release's lines and no actions.
