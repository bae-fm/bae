# AndroidTrackRow

The row every Android track list draws: an album's tracks, a playlist's, the queue's, History's, search's and a work's recordings. A place sets what it shows; the actions are the same everywhere.

- **Lead:** the track's number on the album page (`position`), when it played in History (`time`), none elsewhere. On the album page the current track's title is accent with a speaker (playing) or play (paused) in place of its number, which a screen reader names Now playing or Paused; in a list with covers it is the accent title alone.
- **Cover** (`cover`, the album's title): every list but the album page, whose header shows it; `noCover` draws the empty picture of an album with no cover.
- **Text:** the title, and under it the credit line, the artist and the album joined by a comma. The album page shows the artist only on a compilation and no album.
- **End:** History's listener (`who`) and the duration. The row has no ⋮ and no drag handle.
- A long press opens the row's menu. `menu` draws that state: the pressed state layer behind the row, 8dp past its contents, and the menu under the row's trailing edge, or over it with `menuAbove` for a row near the screen's foot. The layer is a shape of its own, so the row's contents stay where they are.
- In the queue and on the owner's playlist, moving the finger while it still holds the row closes the menu and moves the row. `dragging` draws the row under the finger.

TalkBack offers the menu's actions on the row. The menu offers Play, Play next, Add to queue, Add to playlist… and Credits, then Go to album in every list but the album page; a playlist's page adds Remove from playlist for its owner, and the queue adds Remove from queue (not on the playing track), each under a line.

The row draws its lead with `AndroidTrackLead`.

**In the code:** Android: `AndroidTrackRow` (`ui/components/AndroidTrackRow.kt`), with `TrackMenuItems` (`ui/components/TrackMenu.kt`).
