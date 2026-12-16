extension WorkBudgets {
    static let openSearchExceptions = exceptions(
        of: .openSearch,
        [
            (
                "The search bar rebuilds its Cancel button as it presents and focuses the field",
                ["IosButton": [.body: 6]]
            ),
            (
                "IosLibraryScreen replaces its bar and focuses the search field, which changes the header layout",
                ["IosLibraryScreen": [.body: 6]]
            ),
        ]
    )
}
