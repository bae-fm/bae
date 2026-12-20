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
    /// Typing in the Filter field narrows the list to the releases that
    /// library search finds for the text.
    case filterByText
    /// Cloud in the toolbar shows the uploaded releases.
    case showCloudReleases
    /// A click on the Size heading sorts the releases by size.
    case sortBySize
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
        TurnException(
            interaction: .storageManager(.filterByText),
            turns: 4,
            reason:
                "each typed character opens a new list, and the window lays out as the field takes it and again as the list and its count answer"
        ),
        TurnException(
            interaction: .storageManager(.showCloudReleases),
            turns: 4,
            reason:
                "the window lays out as the control takes the choice and as the new list and its count answer, which land in one turn or in turns of their own; repeats count 2 to 4"
        ),
        TurnException(
            interaction: .storageManager(.sortBySize),
            turns: 3,
            reason:
                "the window lays out as the heading shows the sort, and again as the sorted list and its count answer"
        ),
    ]

    /// Why the views run again as the list's filter, search or sort
    /// changes: the store sets its selection's answer to none and then to
    /// the new list's answer, and replaces the list, whose count answers
    /// after its rows.
    static let listChangeReasons = (
        window:
            "the window runs as its filter, search or sort changes and again as the store's new list replaces the old one",
        inspector:
            "the inspector reads the store's selection answer, which the store sets to none and then to the new list's answer, though it shows Select a release both times",
        footer:
            "the footer runs as the new list replaces the old one and again as its count answers with the new total",
        toolbar:
            "the toolbar's Inspector button and filter control run a second time while the list changes, though they show what they showed before"
    )

    static let storageManagerExceptions: [[Exception]] =
        [
            exceptions(
                of: .storageManager(.filterByText),
                [
                    (
                        listChangeReasons.window,
                        ["MacStorageWindow": [.body: 2]]
                    ),
                    (
                        listChangeReasons.inspector,
                        ["StorageInspector": [.body: 2]]
                    ),
                    (
                        listChangeReasons.footer,
                        [
                            "MacStorageFooterContainer": [.body: 2],
                            "MacStorageFooter": [.body: 2],
                        ]
                    ),
                    (
                        listChangeReasons.toolbar,
                        [
                            "MacIconButton": [.body: 2],
                            "MacSegmentedControl": [.body: 2],
                        ]
                    ),
                ]
            ),
            exceptions(
                of: .storageManager(.showCloudReleases),
                [
                    (
                        listChangeReasons.window,
                        ["MacStorageWindow": [.body: 2]]
                    ),
                    (
                        listChangeReasons.inspector,
                        ["StorageInspector": [.body: 2]]
                    ),
                    (
                        listChangeReasons.footer,
                        [
                            "MacStorageFooterContainer": [.body: 2],
                            "MacStorageFooter": [.body: 2],
                        ]
                    ),
                    (
                        "\(listChangeReasons.toolbar); in one of four runs, when the new list and its count answer in turns of their own",
                        [
                            "MacIconButton": [.body: 2],
                            "MacSegmentedControl": [.body: 2],
                        ]
                    ),
                ]
            ),
            exceptions(
                of: .storageManager(.sortBySize),
                [
                    (
                        listChangeReasons.window,
                        ["MacStorageWindow": [.body: 2]]
                    ),
                    (
                        listChangeReasons.inspector,
                        ["StorageInspector": [.body: 2]]
                    ),
                    (
                        "the footer runs as the sorted list replaces the old one and again as its count answers, though the total stays as it was",
                        ["MacStorageFooterContainer": [.body: 2]]
                    ),
                    (
                        listChangeReasons.toolbar,
                        [
                            "MacIconButton": [.body: 2],
                            "MacSegmentedControl": [.body: 2],
                        ]
                    ),
                ]
            ),

            exceptions(
                of: .storageManager(.selectRelease),
                [
                    (
                        "the inspector builds its contents once the selection is the release and again as the release's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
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
