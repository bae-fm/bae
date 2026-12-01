# IosTrackRow

The row every iOS track list draws: an album's tracks, a playlist's, the queue's, History's, search's and a work's recordings. A place sets what the row shows; its actions are the same everywhere.

- **Lead:** on the album page (`position`), the track's number, or on the current track the speaker while it plays and play while it is paused. In History, the time the track played (`time`), right-aligned in a column before the cover. Elsewhere, none.
- **Cover:** the album's cover (`album`), in every list but the album page, whose header shows it.
- **Words:** the title, in the accent on the current track (`current`), over the artist and the album joined by a comma. The album page shows the artist only when it differs from the album's (`artist`), and no album.
- **End:** in History, the picture of the person who played the track (`who`); the length; and More, which VoiceOver names by the track, such as *Options for Night Ferry*.

The lead, cover, words and length are one button, and VoiceOver reads their words joined. A tap plays from the track on the album page, in a playlist and in the queue, and opens the track's album at the track elsewhere. In the queue a swipe removes the track and a long press moves it, as iOS lists do. A long press moves a track on the owner's playlist too. `dragging` draws the row a finger has lifted to move, raised over the rows on the elevated fill. A hairline divides one row from the next, from the words' edge.

More opens the track menu: Play, Play next, Add to queue, Add to playlist… (while the person can make playlists) and Credits, then Go to album in every list but the album page. The owner's playlist adds Remove from playlist and the queue adds Remove from queue (not on the playing track), in red under a divider (`remove`). `menu` draws the menu open under More, and `menu="above"` over it, as iOS opens a menu from a button near the screen's foot. `IosFullPlayer` opens the same menu without Play.

**In the code:** iOS: `IosTrackRow` (`bae-ios/bae/bae/Components/IosTrackRow.swift`).
