import BaeKitViews

extension WorkBudgets {
    static let refuseRenameLibraryExceptions = exceptions(
        of: .libraryPane(.refuseRenameLibrary),
        [
            (
                "the sheet turns its field and buttons off while the name saves, and on again as the refusal shows under the field",
                [
                    "BoxedField": [.body: 2],
                    "FieldColumn": [.body: 2],
                    "MacButton": [.body: 5],
                    "MacSettingsLibraryRename": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                ]
            )
        ]
    )

    static let dismissLibraryAdminChangeExceptions = exceptions(
        of: .libraryPane(.dismissLibraryAdminChange),
        [
            (
                "Dismiss turns off until the dismissal's answer comes, and the box closes as the dismissed change leaves it in the turn after",
                [
                    "AdminChangesSection": [.body: 3],
                    "MacBoxRows": [.body: 7],
                    "SettingsFormSection": [.body: 7],
                ]
            )
        ]
    )

    static let refuseDismissLibraryAdminChangeExceptions = exceptions(
        of: .libraryPane(.refuseDismissLibraryAdminChange),
        [
            (
                "Dismiss turns off until the refusal comes, and on again as the box shows why",
                [
                    "AdminChangeRow": [.body: 2],
                    "AdminChangesSection": [.body: 2],
                    "MacBoxRows": [.body: 8],
                    "MacButton": [.body: 3],
                    "MacRow": [.body: 2],
                    "MacSection": [.body: 2],
                    "SettingsFormSection": [.body: 8],
                ]
            )
        ]
    )
}
