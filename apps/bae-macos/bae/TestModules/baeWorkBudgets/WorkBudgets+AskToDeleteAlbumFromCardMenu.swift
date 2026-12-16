import BaeKitViews

extension WorkBudgets {
    static let askToDeleteAlbumFromCardMenuExceptions = exceptions(
        of: .askToDeleteAlbumFromCardMenu,
        [
            (
                "The modal content redraws when the confirmation sheet changes.",
                [
                    "ModalHosted": [.body: 6]
                ]
            )
        ]
    )
}
