extension WorkBudgets {
    static let showAlbumTrackPlaylistsTurns = TurnException(
        interaction: .showAlbumTrackPlaylists,
        turns: 3,
        reason:
            "The track menu closes, the playlist sheet appears, and the target read replaces the spinner."
    )

    static let showAlbumTrackPlaylistsExceptions = exceptions(
        of: .showAlbumTrackPlaylists,
        [
            (
                "The sheet opens its playlist read and redraws its content when the answer replaces the spinner.",
                ["LiveReadContainer": [.body: 2]]
            )
        ]
    )
}
