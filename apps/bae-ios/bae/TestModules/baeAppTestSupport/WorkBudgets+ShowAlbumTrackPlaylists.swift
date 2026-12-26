extension WorkBudgets {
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
