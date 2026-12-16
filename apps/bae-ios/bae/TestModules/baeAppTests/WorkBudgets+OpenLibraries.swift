import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as Libraries opens, by why.
    static let openLibrariesExceptions: [Exception] = exceptions(
        of: .openLibraries,
        [
            (
                "the push updates the library screen beneath Libraries, and the listing fills the new screen's rows",
                [
                    "IosLibraryScreen": [.body: 2],
                    "IosNavBar": [.body: 2],
                    "IosSwipeBack": [.body: 2],
                ]
            ),
            (
                "the library reads supply the rows",
                [
                    "LibrariesContents": [.body: 2]
                ]
            ),
        ]
    )
}
