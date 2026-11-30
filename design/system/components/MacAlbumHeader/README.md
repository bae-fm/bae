# MacAlbumHeader

The open album's head, beside its cover, from the top:

- the title, then the artist and the year on one line, the year in tertiary text;
- the release picker (`MacReleasePicker`), when the album has more than one release (`releases`, with `release` the one showing);
- when only another device holds the files (`unplayable`, the device), the words Not on this device in place of Play, whose `MacHelpTag` names the device (`unplayableHover` draws it showing);
- Play, Details and the album's ⋯ (`MacMoreMenu`, boxed), whose menu holds `options`; `optionsOpen` draws it open, `highlighted` the item under the pointer. Details opens the release's Details sheet (`MacReleaseDetails`), which holds what the head no longer shows: the release's label, catalog number, country, year, medium, length and audio, its catalogs' links, its files and its credits;
- after the ⋯, the person's own rating when they have rated the album: the number and one star in the accent, read-only (`rating`, "4 ★", decisions #1219 and #1233). `ratingSystem` is the library's system for albums: `heart` draws one filled heart there at three stars or more and nothing below, and `none` draws nothing.

Rating, and every other action beyond Play and Details, is an item of the ⋯ menu: Rate opens a submenu (decision #1217).

**In the code:** macOS: `MacAlbumHeader` (`Views/Library/AlbumDetail/MacAlbumHeader.swift`) inside `MacAlbumPanel`.
