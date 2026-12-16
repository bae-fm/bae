import BaeKitViews

extension WorkBudgets {
    static let browsePersonSourcesTurns = TurnException(
        interaction: .browsePersonSources,
        turns: 5,
        reason:
            "the window lays out again at each step as the pictures sheet opens over the editor and reads the sources' pictures"
    )

    static let browsePersonSourcesExceptions = exceptions(
        of: .browsePersonSources,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacMenuOpener": [.body: 6],
                    "MacPopUpButton": [.body: 12],
                    "MacSortCriteria": [.body: 3],
                    "MacSortPill": [.body: 3],
                    "MacSourceField": [.body: 12],
                    "SecondaryButtonStyle.Face": [.body: 4],
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "MacPictureSources": [.body: 2],
                    "SubscriptionReader": [.body: 2],
                ]
            ),
        ]
    )
}
