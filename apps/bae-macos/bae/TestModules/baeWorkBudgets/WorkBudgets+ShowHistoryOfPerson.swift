import BaeKitViews

extension WorkBudgets {
    static let showHistoryOfPersonExceptions = exceptions(
        of: .showHistoryOfPerson,
        [
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4]
                ]
            ),
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 6],
                    "MacMenuOpener": [.body: 6],
                ]
            ),
        ]
    )
}
