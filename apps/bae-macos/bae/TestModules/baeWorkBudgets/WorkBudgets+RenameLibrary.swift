import BaeKitViews

extension WorkBudgets {
    static let renameLibraryTurns = TurnException(
        interaction: .renameLibrary,
        turns: 3,
        reason:
            "the window lays out once more as the sheet closes and the library's name changes"
    )

    static let renameLibraryExceptions = exceptions(
        of: .renameLibrary,
        [
            (
                "the sheet's views draw again as the typed name goes back to the field when the rename is sent and the sheet closes",
                [
                    "BoxedField": [.body: 2],
                    "FieldColumn": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacTextField": [.body: 2],
                    "ModalHosted": [.body: 9],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "RenameLibrarySheet": [.body: 2],
                ]
            )
        ]
    )
}
