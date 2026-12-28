# IosTrackRow

The row every iOS track list draws: an album's tracks, a playlist's, the queue's, History's, search's and a work's recordings. A place sets what the row shows; its actions are the same everywhere.

- **Lead:** on the album page (`position`), the track's number at the column's start, on the page's left edge (a track of an album that the library lacks has the number its catalog prints, and the column widens to show the longest on one line), or on the current track the speaker while it plays and play while it is paused. In History, the time the track played (`time`), right-aligned in a column before the cover. Elsewhere, none.
- **Cover:** the album's cover (`album`), in every list but the album page, whose header shows it, or the empty picture where the album has none (`noCover`).
- **Words:** the title, in the accent on the current track (`current`), over the artist and the album joined by a comma. The album page shows the artist only when it differs from the album's (`artist`), and no album.
- **End:** in History, the picture of the person who played the track (`who`), and the length. The row has no More button.

The lead, cover, words and length are one button, and VoiceOver reads their words joined. A tap plays from the track on the album page, in a playlist and in the queue, and opens the track's album at the track elsewhere. A long press opens the track menu, as an iOS context menu does: the screen dims, the sheet and the bars included (a board passes `dimmed` to the screen and to any sheet that holds the row), and the row stays bright on a rounded elevated highlight 8 points in from its edges, a shape of its own, so the row's contents stay where they are. In the queue and on the owner's playlist, moving the finger while it still holds the row closes the menu and moves the row. `dragging` draws the row a finger has lifted to move, raised over the rows on the elevated fill. No line divides the rows. `still` draws a row that plays nothing and opens no menu, as a track of an album that the library lacks: no button, its words plain text.

The track menu offers Play, Play next, Add to queue, Add to playlist… (while the person can make playlists) and Credits, then Go to album in every list but the album page. The owner's playlist adds Remove from playlist and the queue adds Remove from queue (not on the playing track), in red under a divider (`remove`). `menu` draws the row long-pressed with its menu open under it, and `menu="above"` with the menu over it, for a row near the screen's foot. VoiceOver offers the menu's actions on the row. `IosFullPlayer` opens the same menu without Play.

**In the code:** iOS: `IosTrackRow` (`apps/bae-ios/bae/Modules/IosComponents/IosTrackRow.swift`).
