import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as Libraries opens, by why.
    static let openLibrariesExceptions: [Exception] = exceptions(
        of: .openLibraries,
        [
            (
                "the push runs the new screen's bar and swipe back again, and the listing fills the new screen's rows",
                [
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
