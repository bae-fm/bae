import BaeKitViews

extension WorkBudgets {
    static let transferTurns: [TurnException] = [
        TurnException(
            interaction: .openPinningFromActivity,
            turns: 8,
            reason:
                "the sheet dismisses, the screen pushes, and the queue counts, list count and window answer"
        ),
        TurnException(
            interaction: .openSyncFromActivity,
            turns: 6,
            reason: "the sheet dismisses, the settings stack pushes and the restore code answers"
        ),
        TurnException(
            interaction: .leavePinning,
            turns: 3,
            reason: "the pop reveals the library and lays out its grid again"
        ),
        TurnException(
            interaction: .openStorageReleases,
            turns: 8,
            reason: "the screen pushes, then the list count, window and row measurement arrive"
        ),
        TurnException(
            interaction: .leaveStorageReleases,
            turns: 3,
            reason: "the pop reveals Storage and its measurement answers"
        ),
        TurnException(
            interaction: .pinAlbumRelease,
            turns: 3,
            reason: "the native menu dismisses and returns focus to the album"
        ),
        TurnException(
            interaction: .askToUnpinAlbumRelease,
            turns: 4,
            reason: "the native menu dismisses and the confirmation presents"
        ),
        TurnException(
            interaction: .unpinAlbumRelease,
            turns: 3,
            reason:
                "the confirmation dismisses and the album lays out while Unpin's availability changes"
        ),
    ]

    static let transferExceptions: [Exception] =
        activityExceptions + pinningExceptions + storageReleaseExceptions + albumPinExceptions

    private static let activityExceptions: [Exception] =
        exceptions(
            of: .openTransferActivity,
            [
                (
                    "presenting the sheet changes the library's environment and measures the sheet's header",
                    [
                        "IosLibraryScreen": [.body: 2],
                        "IosSheet": [.body: 2],
                    ]
                )
            ]
        )
        + exceptions(
            of: .closeTransferActivity,
            [
                (
                    "dismissing the sheet restores the library's environment",
                    ["IosLibraryScreen": [.body: 2]]
                )
            ]
        )
        + exceptions(
            of: .showActivityProblem,
            [
                (
                    "dismissing the sheet restores the library's environment",
                    ["IosLibraryScreen": [.body: 2]]
                )
            ]
        )
        + exceptions(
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
                    "the library stays in the navigation stack as the sheet dismisses and Settings, Library and Sync appear",
                    [
                        "IosActivityButton": [.body: 3],
                        "IosActivityButtonContainer": [.body: 4],
                        "IosLibraryScreen": [.body: 6],
                        "IosLibraryScreenContainer": [.body: 2],
                        "IosMoreMenu": [.body: 4],
                        "IosNowPlayingBarContainer": [.body: 4],
                        "PersonPictureContainer": [.body: 4],
                    ]
                ),
                (
                    "the settings stack installs the new pages and their Back controls",
                    [
                        "IosList": [.body: 7],
                        "IosNavBar": [.body: 4],
                        "IosSection": [.body: 8],
                        "IosSwipeBack": [.body: 2],
                    ]
                ),
                (
                    "the Sync page acquires its dismissal action and its restore code answers",
                    [
                        "IosRestoreCodeContainer": [.body: 3],
                        "IosSyncStatus": [.body: 3],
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
                        "IosLibraryScreen": [.body: 4],
                        "IosNavBar": [.body: 3],
                        "IosScreen": [.body: 2],
                        "IosSwipeBack": [.body: 3],
                    ]
                ),
                (
                    "the counts and window populate the queue, and the first row reports its height",
                    [
                        "DownloadsScreen": [.body: 2],
                        "DownloadRows": [.body: 2],
                        "IosButton": [.body: 6],
                        "IosButtonLabel": [.body: 6],
                        "IosPinningScreen": [.body: 2],
                        "IosPinsAtOnce": [.body: 2],
                        "IosSegmentedControl": [.body: 5],
                        "LibraryListState": [.body: 2],
                        "PaginatedListContainer": [.body: 3],
                    ]
                ),
            ]
        )
        + exceptions(
            of: .leavePinning,
            [
                (
                    "popping the Pinning screen restores the library's grid and its art",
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
                        "IosNavBar": [.body: 3],
                        "IosSwipeBack": [.body: 3],
                        "IosSwitch": [.body: 2],
                    ]
                ),
                (
                    "the count and window replace the loading list, and the rows report their size",
                    [
                        "Artwork": [.body: 4],
                        "LibraryListState": [.body: 2],
                        "PaginatedListContainer": [.body: 3],
                        "ReleaseRows": [.body: 2],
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
                    "AlbumOptionsMenu": [.body: 3],
                    "AlbumPage": [.body: 3],
                    "AlbumScreen": [.body: 3],
                    "IosAlbumHeader": [.body: 3],
                    "IosButton": [.body: 3],
                    "IosDetailScreen": [.body: 3],
                    "IosMoreMenu": [.body: 3],
                    "IosNavBar": [.body: 3],
                    "IosPageHead": [.body: 3],
                    "IosScreen": [.body: 3],
                ]
            )
        ]
    )
}
