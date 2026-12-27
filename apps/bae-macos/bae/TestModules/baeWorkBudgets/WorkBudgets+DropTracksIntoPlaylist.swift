import BaeKitViews

extension WorkBudgets {
    static let dropTracksIntoPlaylistTurns = TurnException(
        interaction: .queueAndPlaylists(.dropTracksIntoPlaylist),
        turns: 4,
        reason:
            "the line shows as the drag holds over the list, the drop's text loads in a turn of its own, and the write then adds the rows; a playlist that was empty also changes its head"
    )

    static let dropTracksIntoPlaylistExceptions = exceptions(
        of: .queueAndPlaylists(.dropTracksIntoPlaylist),
        [
            (
                "the list draws the line as the drag holds over it, takes it off and marks the write's place as it is let go, and draws the added rows and no line as the write returns; an empty playlist's section also draws it no longer empty",
                [
                    "PlaylistEntriesSection": [.body: 2],
                    "PlaylistEntryList": [.body: 6],
                ]
            )
        ]
    )
}
