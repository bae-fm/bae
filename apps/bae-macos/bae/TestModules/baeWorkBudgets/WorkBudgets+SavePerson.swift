import BaeKitViews

extension WorkBudgets {

    static let savePersonExceptions = exceptions(
        of: .savePerson,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacPopUpButton": [.body: 6],
                    "MacSourceField": [.body: 6],
                    "PrimaryButtonStyle.Face": [.body: 3],
                ]
            )
        ]
    )
}
