# AndroidTrackRow

The row every Android track list draws: an album's tracks, a playlist's, the queue's, History's, search's and a work's recordings. A place sets what it shows; the actions are the same everywhere (`TrackOptionsMenu`).

- **Lead:** the track's number on the album page (`position`), when it played in History (`time`), none elsewhere. On the album page the current track's title is accent with a speaker (playing) or play (paused) in place of its number, which a screen reader names Now playing or Paused; in a list with covers it is the accent title alone.
- **Cover** (`cover`, the album's title): every list but the album page, whose header shows it.
- **Text:** the title, and under it the credit line, the artist and the album joined by a middle dot. The album page shows the artist only on a compilation and no album.
- **End:** History's listener (`who`), the duration, and ⋮, which a screen reader names by the track, such as *Options for Night Ferry*. `menu` draws the menu open under it, as `AndroidMoreMenu` does. The queue adds the drag handle (`handle`), which TalkBack names Drag to reorder.
- `dragging` lifts the row under the finger: the playlist's owner moves a track after a long press, and the queue's handle moves a queued one.

The menu offers Play, Play next, Add to queue, Add to playlist… and Credits, then Go to album in every list but the album page; a playlist's page adds Remove from playlist for its owner, and the queue adds Remove from queue (not on the playing track), each under a line.

The row draws its lead with `AndroidTrackLead`.

**In the code:** Android: `AndroidTrackRow` (`ui/albumdetail/AndroidTrackRow.kt`), with `TrackOptionsMenu`.
