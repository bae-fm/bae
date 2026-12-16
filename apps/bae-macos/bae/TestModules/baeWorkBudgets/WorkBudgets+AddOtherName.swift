import BaeKitViews

extension WorkBudgets {

    static let addOtherNameExceptions = exceptions(
        of: .addOtherName,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "SecondaryButtonStyle.Face": [.body: 4]
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "BoxedField": [.body: 3]
                ]
            ),
        ]
    )
}
