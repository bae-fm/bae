import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as the removal of another library runs, by why.
    static let removeLibraryExceptions: [Exception] = exceptions(
        of: .removeLibrary,
        [
            (
                "the rows dim as the removal starts and return when it ends",
                ["LibraryActionAvailability": [.body: 4]]
            )
        ]
    )

    static let retryLibraryFilesExceptions: [Exception] = exceptions(
        of: .retryLibraryFiles,
        [
            (
                "the dialog closes on Retry and opens again with the new reason",
                ["FilesRemainAlert": [.body: 2]]
            ),
            (
                "the finishing's step takes the spinner's place",
                ["IosProgressContainer": [.body: 2]]
            ),
            (
                "the finishing's steps take the list's place, then the list returns",
                ["LibrariesContents": [.body: 2]]
            ),
        ]
    )
}
