import BaeKitViews

extension WorkBudgets {
    static let transferExceptions: [Exception] =
        activityExceptions + pinningExceptions + storageReleaseExceptions + albumPinExceptions

    private static let activityExceptions: [Exception] =
        exceptions(
            of: .dismissActivityProblem,
            [
                (
                    "dismissing the last problem replaces the list with the empty message",
                    [
                        "ActivitySheetContent": [.body: 2],
                        "IosActivity": [.body: 2],
                    ]
                )
            ]
        )
        + [.pausePinningFromActivity, .resumePinningFromActivity]
        .flatMap { interaction in
            exceptions(
                of: interaction,
                [
                    (
                        "the pinning query's next answer changes the sheet's transfer line",
                        [
                            "ActivitySheetContent": [.body: 2],
                            "IosActivity": [.body: 2],
                            "IosList": [.body: 2],
                            "IosSection": [.body: 2],
                            "IosTransferLine": [.body: 2],
                        ]
                    )
                ]
            )
        }
        + exceptions(
            of: .openSyncFromActivity,
            [
                (
                    "the settings stack installs the new pages and their Back controls",
                    [
                        "IosNavBar": [.body: 4],
                        "IosSwipeBack": [.body: 2],
                    ]
                ),
                (
                    "the Sync page acquires its dismissal action and its restore code answers",
                    [
                        "IosRestoreCodeContainer": [.body: 3],
                        "IosSyncStatusContainer": [.body: 3],
                    ]
                ),
            ]
        )

    private static let pinningExceptions: [Exception] =
        exceptions(
            of: .openPinningFromActivity,
            [
                (
                    "the sheet dismisses and the screen's dismissal action reaches its bar",
                    [
                        "IosNavBar": [.body: 3],
                        "IosScreen": [.body: 2],
                        "IosSwipeBack": [.body: 2],
                    ]
                ),
                (
                    "Pins at once's choice binds its selection with closures over the read's count, which SwiftUI cannot compare, so it finds the binding changed and runs the control's body on each window update while the page appears",
                    ["IosSegmentedControl": [.body: 5]]
                ),
                (
                    "the counts and window populate the queue, and the first row reports its height",
                    [
                        "DownloadsScreen": [.body: 2],
                        "IosButton": [.body: 4],
                        "IosPinningScreen": [.body: 2],
                        "IosPinsAtOnce": [.body: 2],
                        "LibraryListState": [.body: 2],
                        "PaginatedListContainer": [.body: 2],
                    ]
                ),
            ]
        )
        + exceptions(
            of: .cancelPin,
            [("the empty queue takes the populated list's place", ["LibraryListState": [.body: 2]])]
        )

    private static let storageReleaseExceptions: [Exception] =
        exceptions(
            of: .openStorageReleases,
            [
                (
                    "the push updates the two pages' bars and swipe-back actions",
                    [
                        "IosNavBar": [.body: 2],
                        "IosSwipeBack": [.body: 2],
                    ]
                ),
                (
                    "the count and window replace the loading list",
                    [
                        "LibraryListState": [.body: 2],
                        "PaginatedListContainer": [.body: 3],
                    ]
                ),
            ]
        )
        + [.filterStorageAll, .filterStoragePinned, .filterStorageNotPinned]
        .flatMap { interaction in
            exceptions(
                of: interaction,
                [
                    (
                        "the new query answers and replaces the previous list",
                        ["PaginatedListContainer": [.body: 2]]
                    )
                ]
            )
        }

    private static let albumPinExceptions = exceptions(
        of: .unpinAlbumRelease,
        [
            (
                "the confirmation closes and the album changes its menu while the unpin call runs",
                [
                    "AlbumOptionsMenu": [.body: 2],
                    "AlbumOptionsMenuFace": [.body: 2],
                    "AlbumPage": [.body: 2],
                    "AlbumScreen": [.body: 2],
                    "IosDetailScreen": [.body: 2],
                    "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 2],
                    "IosScreen": [.body: 2],
                ]
            )
        ]
    )
}
