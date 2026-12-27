import BaeKitViews

extension WorkBudgets {
    static let cancelLibraryCreationTurns = TurnException(
        interaction: .welcome(.cancelLibraryCreation),
        turns: 3,
        reason:
            "the name step goes away and the welcome lays out again when the library listing answers"
    )

    static let cancelLibraryCreationExceptions = exceptions(
        of: .welcome(.cancelLibraryCreation),
        [
            (
                "the logo changes size when the welcome receives the empty library list",
                [
                    "Logo": [.body: 2]
                ]
            ),
            (
                "Cancel draws its pressed and released states",
                [
                    "MacBorderlessButtonStyle.Face": [.body: 2]
                ]
            ),
            (
                "the welcome updates as the library and saved-code listings answer",
                [
                    "MacWelcomeHome": [.body: 3]
                ]
            ),
        ]
    )
}
