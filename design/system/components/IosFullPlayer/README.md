# IosFullPlayer

The full player, as an iPhone opens it from the mini player: a card over the whole screen with its grabber, the cover, the title over the artist with More beside them, the line of how far the track has played with the time played and the time left, previous, play or pause and next, the volume, and at its foot Play on…, the queue and repeat. `waiting` turns a spinner in play's place while the track waits on storage; `noCover` draws the cover's tile with no picture; `casting` draws Play on in the accent while a receiver plays; `noVolume`, playing on a receiver that takes no volume from bae, names where the volume is set in place of the slider.

More opens the track menu of `IosTrackRow` without Play: Play next, Add to queue, Add to playlist…, Credits and Go to album. `menu` draws it open under More. `removed`, a track no longer in the library, draws the cover's tile with no picture and the words Removed from library with no artist, and leaves More out.

**In the code:** iOS: `IosFullPlayer` (`apps/bae-ios/bae/Modules/IosComponents/IosFullPlayer.swift`).
