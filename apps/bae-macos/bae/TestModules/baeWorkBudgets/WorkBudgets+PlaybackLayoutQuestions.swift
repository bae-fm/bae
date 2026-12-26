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
        .resumeNowPlaying: 0,
        .pauseNowPlaying: 0,
        .nextTrack: 0,
        .previousTrack: 0,
        .restartTrack: 0,
        .seekNowPlaying: 0,
        .changePlaybackVolume: 0,
        // The receiver's line takes the slider's place.
        .dragVolumeAsAReceiverTakesIt: 3,
        .mutePlayback: 0,
        .unmutePlayback: 0,
        .repeatContext: 0,
        .repeatTrack: 0,
        .repeatOff: 0,
        .goToNowPlaying: 0,
        // The menu's rows, their dividers and the panel's face.
        .openNowPlayingMenu: 49,
        .toggleRemainingTime: 0,
        // The picker's words, and the popover's face, backdrop and shadow.
        .openPlayOn: 47,
        .pairAirPlayPinThenPassword: 193,
        .pairAirPlayRefusedPin: 154,
        .pairAirPlayRefusedPassword: 161,
        .undoAirPlayPin: 0,
        .redoAirPlayPin: 0,
        .refuseRepeatModeFromPlaybackMenu: 0,
        .shuffleNothingFromPlaybackMenu: 0,
        .pauseBetweenSidesFromPlaybackMenu: 0,
        .restoreOnLaunchFromPlaybackMenu: 0,
        .showPlaybackFailure: 0,
        .showPlaybackFailureOverPreview: 0,
        .dismissPlaybackFailure: 0,
        .pairAgain: 0,
        .pairAgainOnRefusingReceiver: 0,
        .dismissCastRefusal: 0,
        .startPreview: 20,
        .endPreview: 0,
        .endPreviewUnderAlert: 0,
        .changePlaybackPosition: 0,
        .shuffleLibraryFromMenu: 14,
    ]
}
