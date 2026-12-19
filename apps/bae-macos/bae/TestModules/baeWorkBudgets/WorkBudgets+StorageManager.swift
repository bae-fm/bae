import BaeKitViews

/// Actions the person can take in the Storage Manager window.
enum StorageManagerInteraction: Hashable, Sendable {
    /// A click on a release's row selects it and shows it in the inspector.
    case selectRelease
    /// Command-click adds a release to the selection.
    case commandClickRelease
    /// Move to cloud in a row's menu asks before it moves the release.
    case askToMoveToCloud
    /// Move to cloud on the question moves the release.
    case confirmMoveToCloud
    /// Pin in a row's menu queues the release's files to download.
    case pinRelease
    /// Unpin in a row's menu asks before it removes the release's files.
    case askToUnpin
    /// Unpin on the question unpins the release.
    case confirmUnpin
}

extension WorkBudgets {
    static let storageManagerTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .storageManager(.selectRelease),
            turns: 6,
            reason:
                "the window lays out as the selection changes, as core answers for it, and as the inspector opens the release and its files"
        ),
        TurnException(
            interaction: .storageManager(.commandClickRelease),
            turns: 4,
            reason:
                "the window lays out as the selection changes and again as core answers for it and the inspector asks for one release"
        ),
    ]

    static let storageManagerExceptions: [[Exception]] =
        [
            exceptions(
                of: .storageManager(.selectRelease),
                [
                    (
                        "the inspector builds its contents once the selection is the release and again as the release's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            )
        ]
        + [
            .askToMoveToCloud, .confirmMoveToCloud, .askToUnpin, .confirmUnpin,
        ]
        .map { interaction in
            exceptions(
                of: .storageManager(interaction),
                [
                    (
                        "the right click selects the row, and the inspector's transfer controls draw again as the selected release's read answers",
                        ["StorageTransferControls": [.body: 4]]
                    )
                ]
            )
        }
}
