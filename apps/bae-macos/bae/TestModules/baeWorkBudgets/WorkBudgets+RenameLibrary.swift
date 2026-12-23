import BaeKitViews

extension WorkBudgets {
    static let renameLibraryExceptions = exceptions(
        of: .renameLibrary,
        [
            (
                "the sheet's field draws again as the typed name goes back to it when the rename is sent and the sheet closes",
                [
                    "BoxedField": [.body: 2]
                ]
            )
        ]
    )
}
