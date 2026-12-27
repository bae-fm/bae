import BaeKitViews

extension WorkBudgets {
    static let readComposerSortOverArtistsExceptions = exceptions(
        of: .libraryGrid(.readComposerSortOverArtists),
        [
            (
                "The artists' list shows nothing of the composers' sort, so it runs no body.",
                ["BrowseList": [.body: 0]]
            )
        ]
    )
}
