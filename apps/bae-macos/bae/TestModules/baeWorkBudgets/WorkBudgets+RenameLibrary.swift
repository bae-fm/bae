import BaeKitViews

extension WorkBudgets {
    static let renameLibraryExceptions = exceptions(
        of: .renameLibrary,
        [
            (
                "the Rename button's face draws pressed while the click is down, then drawn normally again as the click ends",
                [
                    "PrimaryButtonStyle.Face": [.body: 2]
                ]
            )
        ]
    )
}
