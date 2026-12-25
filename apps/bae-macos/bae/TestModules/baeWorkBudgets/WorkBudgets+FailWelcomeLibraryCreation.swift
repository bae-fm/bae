import BaeKitViews

extension WorkBudgets {
    static let failWelcomeLibraryCreationExceptions = exceptions(
        of: .welcomeRecovery(.failCreation),
        [
            (
                "the name step turns its field and buttons off while the creation runs, then on again with why it failed",
                [
                    "FieldColumn": [.body: 2],
                    "MacBorderlessButtonStyle.Face": [.body: 3],
                    "MacStep": [.body: 2],
                    "MacStepActions": [.body: 2],
                    "MacTextField": [.body: 2],
                    "MacWelcomeCreate": [.body: 2],
                ]
            )
        ]
    )
}
