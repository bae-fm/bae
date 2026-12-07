# AndroidFullPlayer

The full player, in a sheet over the library: Collapse and More (⋮, which opens the track's menu: Play next, Add to queue, Add to playlist…, Credits and Go to album; `menu` draws it open, and `removed`, a track no longer in the library, leaves More out), the cover, title, artists, seek bar (with no held parts: the full player shows none), previous / play / next (`AndroidTransport`, `large`), repeat, and mute beside the volume bar (`AndroidVolumeSlider`, at `volume`). The upcoming queue continues under it.

`noVolume` (the receiver's name), as the Mac bar's: playing on a receiver that takes no volume from bae, the volume row is "Volume is set on Living Room" in place of mute and the slider.


**In the code:** Android: `AndroidFullPlayer` (`ui/playback/AndroidFullPlayer.kt`), taking the track and the seek row, transport, secondary controls and volume as slots; `AndroidFullPlayerContainer`, in the same file, reads the session and opens the sheet.
