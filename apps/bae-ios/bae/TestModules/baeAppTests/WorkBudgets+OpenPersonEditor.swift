extension WorkBudgets {
    static let openPersonEditorTurns = TurnException(
        interaction: .openPersonEditor,
        turns: 7,
        reason:
            "The editor presents its sheet and fills the fields and picture rows as their reads answer."
    )

    static let openPersonEditorExceptions = exceptions(
        of: .openPersonEditor,
        [
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["DetailReadContainer": [.body: 3], "LiveReadContainer": [.body: 4]]
            ),
            (
                "The editor presents its sheet and fills the fields and picture rows as their reads answer.",
                [
                    "IosButton": [.body: 9], "IosEditBody": [.body: 3],
                    "IosKeptPictures": [.body: 3], "IosLinkedRecords": [.body: 3],
                    "IosOtherNames": [.body: 3], "IosSheet": [.body: 3],
                    "IosSourceField": [.body: 9], "IosTextField": [.body: 8],
                ]
            ),
        ]
    )
}
