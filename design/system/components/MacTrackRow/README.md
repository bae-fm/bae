# MacTrackRow

The row every Mac track list draws: an album's tracks, a playlist's, the queue's, History's, search's and a work's recordings. A place sets what the row shows, and the menu offers the same actions everywhere.

- **Lead:** the track's number on the album page (`position`), drawn with `MacTrackLead`: Play (or Pause) under the pointer, the speaker on the current track. A playlist's number (`number`) or the time a play started in History (`time`) hangs in a column left of the cover, 20pt and 56pt wide, right-aligned, so the covers and the list's headings share one edge. Other lists have no lead.
- **Cover** (`cover`, the album's title): 40pt, in every list but the album page, whose header shows the cover.
- **Text:** the title, and under it the credit line: the artist and the album joined by a comma. The album page shows the artist on a compilation only, and no album. The playing track's title (`current`) is in the accent, except in History.
- **End:** History's listener (`who`, a `MacPersonTag`), the length, and the slot for the stars after the row.
- **Saving** (`saving`, the share written): while a Save as of the track runs, a `MacProgressRing` stands in the length's place, in the same width, and the length comes back when the save ends. The ring shows in every list of tracks, and not in the now-playing bar or the queue's now-playing card.
- `hover` tints the row. In the queue, `remove` names the button that takes the row out of the queue (Remove from queue). The row keeps the button's place at its end and shows the button under the pointer.
- `lifted` fades the row that a move leaves in its place, and `dragging` raises the copy under the pointer.

A row with a cover sits inside its list's inset and is as tall as the album page's two-line row. `bleed` lines a row's cover up with a page's edge instead (a work's recordings), its fill reaching 8pt past, as the album page's rows do with their numbers.

| Prop | What it does |
|---|---|
| `opens` | The row is a search result, which a click opens: one button, which VoiceOver names by the title, the credit line, the length and the stars, joined with commas. |
| `picked` | The track is among the tracks picked together, in any list: the row sits on the soft accent, and its texts read as selected, as the app marks them. |
| `rating` | The stars you gave the track (1 to 5). The row always keeps a slot for them after it, in every list, and the slot is empty when you gave none, so every row's length lines up. |
| `ratingSystem` | The library's system for tracks: `heart` puts one `Heart` in the slot when `rating` is three or more, and `none` draws no slot. |

The row's context menu offers Play, Play next and Add to queue; under a line, Rate (or Add heart or Remove heart), Add to playlist, Credits and Save as…; and under another line, Go to album, in every list but the album page. A playlist's page adds Remove from playlist for its owner, and the queue adds Remove from queue, each under a line. With several tracks picked the menu offers Play N tracks, Play next and Add to queue, and under a line Add to playlist. The now-playing bar and the queue's now-playing card offer the menu without Play and the Remove items.

**In the code:** macOS: `MacTrackRow` (`apps/bae-macos/bae/Modules/LibraryKit/AlbumTracks/MacTrackRow.swift`) draws every track list, as drawn from its values, with `picked`. The album page draws it from `TrackRowView` there, which follows the pointer and the jump's flash for it and draws the stars' slot beside it, with `TrackMenu` (`apps/bae-macos/bae/Modules/LibraryKit/AlbumTracks/TrackMenu.swift`). A playlist's page draws it in `PlaylistEntryList`, the queue in `MacQueueRow`, History in `MacHistoryPage`, search in `MacSearchCard`, and a work's recordings and a composer's track credits in `PageTrackRow` (`apps/bae-macos/bae/Modules/LibraryKit/PageTrackRow.swift`). Every list but the album page opens the menu through `listedTrackMenu` (`apps/bae-macos/bae/Modules/LibraryKit/ListedTrackMenu.swift`).
