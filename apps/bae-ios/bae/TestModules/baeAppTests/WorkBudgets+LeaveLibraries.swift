import BaeKitViews

/// The window lays out in more turns than the default as Libraries closes.
extension WorkBudgets {
    static let leaveLibrariesTurns = TurnException(
        interaction: .leaveLibraries,
        turns: 3,
        reason:
            "the pop and the answers the library's grid takes while it shows again lay the window out in turns of their own"
    )

    /// Each view type over its default as Libraries closes, by why.
    static let leaveLibrariesExceptions: [Exception] = exceptions(
        of: .leaveLibraries,
        [
            (
                "the library's grid runs again as the pop shows it and its list answers; its tiles and its screen run with it",
                [
                    "AlbumGrid": [.body: 2],
                    "Artwork": [.body: 2],
                    "IosAlbumGrid": [.body: 2],
                    "IosLibraryScreen": [.body: 2],
                    "LibraryListState": [.body: 2],
                ]
            )
        ]
    )
}
