extension WorkBudgets {
    static let resumeNowPlayingTurns = TurnException(
        interaction: .resumeNowPlaying,
        turns: 3,
        reason:
            "The Play button shows press and release, then the playback read changes its glyph to Pause."
    )

    static let pauseNowPlayingTurns = TurnException(
        interaction: .pauseNowPlaying,
        turns: 3,
        reason:
            "The Pause button shows press and release, then the playback read changes its glyph to Play."
    )
}
