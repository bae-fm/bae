import BaeKitViews

/// The window lays out in more turns than the default as Libraries opens.
extension WorkBudgets {
    static let openLibrariesTurns = TurnException(
        interaction: .openLibraries,
        turns: 10,
        reason:
            "the push, the menu's closing and the answers of the library listing lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

    /// Each view type over its default as Libraries opens, by why.
    static let openLibrariesExceptions: [Exception] = exceptions(
        of: .openLibraries,
        [
            (
                "the screen runs its body as it is made and again when the library listing answers, which fills its rows and its removal alerts; its bar and the library's screen under it run again with the push",
                [
                    "IosLibraryScreen": [.body: 2],
                    "IosNavBar": [.body: 2],
                    "IosScreen": [.body: 2],
                    "IosSwipeBack": [.body: 2],
                    "LibrariesScreenContainer": [.body: 2],
                    "LibraryRemovalAlerts": [.body: 2],
                ]
            )
        ]
    )
}
