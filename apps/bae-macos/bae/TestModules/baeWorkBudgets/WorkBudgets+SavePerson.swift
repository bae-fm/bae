import BaeKitViews

extension WorkBudgets {

    static let savePersonExceptions = exceptions(
        of: .savePerson,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 15],
                    "MacMenuOpener": [.body: 12],
                    "MacPopUpButton": [.body: 6],
                    "MacSortCriteria": [.body: 6],
                    "MacSortPill": [.body: 6],
                    "MacSourceField": [.body: 6],
                    "ModalHosted": [.body: 6],
                    "PrimaryButtonStyle.Face": [.body: 3],
                ]
            )
        ]
    )
}
