import BaeKitViews

/// The work of an *Import* that waits for core to answer a title, a pick or
/// *Reset to file metadata*.
extension WorkBudgets {
    static let importOverTypedTitleExceptions = [
        ImportPaneInteraction.importOverTypedTitle, .importTwiceOverTypedTitle,
    ]
    .flatMap {
        exceptions(
            of: .importPane($0),
            [
                (
                    "The title's field runs as Import takes its focus and as the stored title arrives, and the pane's part runs as the title is stored and as the import starts.",
                    [
                        "CommittedTextField": [.body: 2],
                        "SplitPart": [.body: 2],
                    ]
                )
            ]
        )
    }

    static let importAfterLaterTitleExceptions =
        exceptions(
            of: .importPane(.importAfterLaterTitle),
            [
                (
                    "The title's field runs as the stored title arrives, and the pane's part runs as the title is stored and as the import starts.",
                    [
                        "CommittedTextField": [.body: 2],
                        "SplitPart": [.body: 2],
                    ]
                )
            ]
        )
        + exceptions(
            of: .importPane(.importAfterUnsentTitle),
            [
                (
                    "The pane's part runs as the title is stored and as the import starts.",
                    ["SplitPart": [.body: 2]]
                )
            ]
        )

    static let importOverTitleOfReturnedFolderTurns = TurnException(
        interaction: .importPane(.importOverTitleOfReturnedFolder),
        turns: 2,
        reason:
            "The pane takes the title core stored, then the import's progress."
    )

    static let importOverTitleOfReturnedFolderExceptions = exceptions(
        of: .importPane(.importOverTitleOfReturnedFolder),
        [
            (
                "The returned folder's field runs as the stored title arrives, and the pane's part runs as the title is stored and as the import starts.",
                [
                    "CommittedTextField": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
    )

    static let refuseImportOverStoppedSelectionTitleExceptions = exceptions(
        of: .importPane(.refuseImportOverStoppedSelectionTitle),
        [
            (
                "The alert shows the field's refusal, then says that the selection's command changed nothing.",
                ["ErrorAlert": [.body: 2]]
            ),
            (
                "The list's split gives its pane the selection's pane, then the refused folder's.",
                ["SplitPart": [.body: 2]]
            ),
        ]
    )

    static let importOverPendingResetExceptions = exceptions(
        of: .importPane(.importOverPendingReset),
        [
            (
                "The pane's part runs as the reset ends, which turns Identify automatically back on, and as the import starts.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let importOverCancelledPickExceptions = exceptions(
        of: .importPane(.importOverCancelledPick),
        [
            (
                "The pane's part runs as the audio's change ends the pick and as the import starts.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let pickOverCancelledPickExceptions = exceptions(
        of: .importPane(.pickOverCancelledPick),
        [
            (
                "The picked row's step line reads the new apply: its reader runs as the apply starts and as its read begins.",
                ["SubscriptionReader": [.body: 2]]
            )
        ]
    )

    static let pickOverCancelledPicksExceptions = exceptions(
        of: .importPane(.pickOverCancelledPicks),
        [
            (
                "The picked row's step line reads the new apply: its reader runs as the apply starts and as its read begins.",
                ["SubscriptionReader": [.body: 2]]
            )
        ]
    )

    static let importOverPendingPickExceptions = exceptions(
        of: .importPane(.importOverPendingPick),
        [
            (
                "The pane's part runs as the pick ends and as the import starts.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let refuseImportOverPendingResetExceptions = exceptions(
        of: .importPane(.refuseImportOverPendingReset),
        [
            (
                "The draft runs as the pane's failure arrives and as the reset's wait ends.",
                [
                    "CardHeader": [.body: 2],
                    "MacImportFolder": [.body: 2],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
    )
}
