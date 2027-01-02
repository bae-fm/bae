extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of playback:
    /// the now playing bar, Play on and pairing, the audio preview and the
    /// pause between sides.
    static let playbackLayoutQuestionTotals: [Interaction: Int] = [
        .previewOverlay(.close): 0,
        .previewOverlay(.pressEscape): 0,
        .previewOverlay(.clickScrim): 0,
        .previewOverlay(.clickSheet): 0,
        // The seek bar's view answers as the button beside it changes its
        // glyph.
        .previewOverlay(.pause): 4,
        .previewOverlay(.play): 0,
        .previewOverlay(.seek): 0,
        .sidePause(.pressReturn): 0,
        .sidePause(.pressEscape): 0,
        .sidePause(.play): 0,
        .sidePause(.close): 0,
        .sidePause(.clickCard): 0,
        // The card grows by the hint, which lays out the box and the buttons.
        .sidePause(.clearKeepPausing): 41,
        .sidePause(.clickScrim): 0,
        // The countdown's line is a label that ticks, which keeps its size.
        .sidePause(.countDown): 0,
        .playback(.resumeNowPlaying): 0,
        .playback(.pauseNowPlaying): 0,
        .playback(.nextTrack): 0,
        .playback(.previousTrack): 0,
        .playback(.restartTrack): 0,
        .playback(.seekNowPlaying): 0,
        .playback(.changePlaybackVolume): 0,
        // The receiver's line takes the slider's place.
        .playback(.dragVolumeAsAReceiverTakesIt): 3,
        .playback(.mutePlayback): 0,
        .playback(.unmutePlayback): 0,
        .playback(.repeatContext): 0,
        .playback(.repeatTrack): 0,
        .playback(.repeatOff): 0,
        .playback(.goToNowPlaying): 0,
        // The menu's rows, their dividers and the panel's face.
        .playback(.openNowPlayingMenu): 49,
        .playback(.toggleRemainingTime): 0,
        // The picker's words, and the popover's face, backdrop and shadow.
        .playback(.openPlayOn): 47,
        .playback(.pairAirPlayPinThenPassword): 193,
        .playback(.pairAirPlayRefusedPin): 154,
        .playback(.pairAirPlayRefusedPassword): 161,
        .playback(.undoAirPlayPin): 0,
        .playback(.redoAirPlayPin): 0,
        .playback(.refuseRepeatModeFromPlaybackMenu): 0,
        .playback(.refuseMuteFromPlaybackMenu): 0,
        .playback(.shuffleNothingFromPlaybackMenu): 0,
        .playback(.pauseBetweenSidesFromPlaybackMenu): 0,
        .playback(.restoreOnLaunchFromPlaybackMenu): 0,
        .playback(.showPlaybackFailure): 0,
        .playback(.showPlaybackFailureOverPreview): 0,
        .playback(.dismissPlaybackFailure): 0,
        .playback(.pairAgain): 0,
        .playback(.pairAgainOnRefusingReceiver): 0,
        .playback(.dismissCastRefusal): 0,
        .playback(.startPreview): 20,
        .playback(.endPreview): 0,
        .playback(.endPreviewUnderAlert): 0,
        .playback(.changePlaybackPosition): 0,
        .playback(.shuffleLibraryFromMenu): 14,
    ]
}
