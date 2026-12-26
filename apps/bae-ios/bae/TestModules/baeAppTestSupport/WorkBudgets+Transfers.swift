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
                        "IosActivitySheet": [.body: 2],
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
                            "IosActivitySheet": [.body: 2],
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
                    "the counts and window populate the queue, and the first row reports its height",
                    [
                        "IosStoragePinning": [.body: 2],
                        "IosButton": [.body: 4],
                        "IosPinningScreen": [.body: 2],
                        "IosPinsAtOnce": [.body: 2],
                        "IosSegmentedControl": [.body: 2],
                        "LibraryListState": [.body: 2],
                        "PaginatedListContainer": [.body: 2],
                    ]
                ),
                (
                    "the queue draws placeholders as its count answers and then the arriving rows",
                    ["KeptListRows": [.body: 2]]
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
                (
                    "the releases draw placeholders as their count answers and then the arriving rows",
                    ["KeptListRows": [.body: 2]]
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
                    "IosAlbumMenu": [.body: 2],
                    "IosAlbumMenuFace": [.body: 2],
                    "IosAlbumPageContent": [.body: 2],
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
