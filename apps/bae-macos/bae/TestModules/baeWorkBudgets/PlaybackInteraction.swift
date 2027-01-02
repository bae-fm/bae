/// What the person does with playback, and what core pushes about it.
enum PlaybackInteraction: Hashable, Sendable {
    /// Press Play in the now playing bar.
    case resumeNowPlaying
    /// Press Pause in the now playing bar.
    case pauseNowPlaying
    /// Press Next in the now playing bar, or choose Next Track in the
    /// Playback menu.
    case nextTrack
    /// Press Previous near the start of the playing track, or choose Previous
    /// Track in the Playback menu.
    case previousTrack
    /// Press Previous past the first three seconds of the playing track.
    case restartTrack
    /// Drag the playing track’s seek bar to a new position.
    case seekNowPlaying
    /// Drag the playback volume slider.
    case changePlaybackVolume
    /// Drag the volume slider while playback moves to a receiver that takes
    /// no volume.
    case dragVolumeAsAReceiverTakesIt
    /// Press Mute in the now playing bar, or choose Mute in the Playback menu.
    case mutePlayback
    /// Press Unmute in the now playing bar.
    case unmutePlayback
    /// Press Repeat while repeat is off, or choose a Playback menu command
    /// that sets the mode to All.
    case repeatContext
    /// Press Repeat while the queue repeats what it plays from, or choose One
    /// in the Playback menu's Repeat submenu.
    case repeatTrack
    /// Press Repeat while the queue repeats the playing track.
    case repeatOff
    /// Click the playing track in the now playing bar.
    case goToNowPlaying
    /// Right click the playing track in the now playing bar.
    case openNowPlayingMenu
    /// Click the first time of the now playing bar's seek bar.
    case toggleRemainingTime
    /// Press Play on in the now playing bar.
    case openPlayOn
    /// Pair on the pairing sheet's PIN, after which the receiver asks for a
    /// password.
    case pairAirPlayPinThenPassword
    /// Pair on the pairing sheet's PIN, which the receiver refuses.
    case pairAirPlayRefusedPin
    /// Pair on the pairing sheet's password, which the receiver refuses.
    case pairAirPlayRefusedPassword
    /// Undo in the pairing sheet's PIN.
    case undoAirPlayPin
    /// Redo in the pairing sheet's PIN.
    case redoAirPlayPin
    /// Cycle Repeat Mode in the Playback menu, when core cannot save the mode,
    /// shows why in an alert.
    case refuseRepeatModeFromPlaybackMenu
    /// Mute in the Playback menu, when core cannot save the mute, shows why in
    /// an alert.
    case refuseMuteFromPlaybackMenu
    /// Shuffle Library in the Playback menu, when core has nothing to play,
    /// says so in an alert.
    case shuffleNothingFromPlaybackMenu
    /// Pause Between Sides and Discs in the Playback menu turns the setting
    /// off.
    case pauseBetweenSidesFromPlaybackMenu
    /// Restore on Launch in the Playback menu saves the choice.
    case restoreOnLaunchFromPlaybackMenu
    /// Core's playback failure shows in an alert.
    case showPlaybackFailure
    /// A playback failure shows over the audio preview.
    case showPlaybackFailureOverPreview
    /// OK in the playback failure's alert dismisses it.
    case dismissPlaybackFailure
    /// Pair again… in the alert of a receiver that forgot this Mac casts to
    /// it.
    case pairAgain
    /// Pair again… on a receiver that refuses the cast shows its refusal.
    case pairAgainOnRefusingReceiver
    /// OK in the alert of a refused cast closes it.
    case dismissCastRefusal
    /// Core starts an audio preview.
    case startPreview
    /// Core ends the audio preview.
    case endPreview
    /// Core ends the audio preview under an alert.
    case endPreviewUnderAlert
    /// Core reports a new position of the playing track.
    case changePlaybackPosition
    /// Shuffle Library in the Playback menu plays the library shuffled.
    case shuffleLibraryFromMenu
}
