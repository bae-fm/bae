import BaeKitViews

extension WorkBudgets {
    static let focusSearchFromViewMenuTurns = TurnException(
        interaction: .focusSearchFromViewMenu,
        turns: 24,
        reason:
            "the field's keyboard focus and the text caret lay the window out in turn after turn as the field takes the keyboard"
    )
    static let focusSearchFromViewMenuExceptions = exceptions(
        of: .focusSearchFromViewMenu,
        [
            (
                "a button draws again as the click presses it, as its menu opens and closes, and as the choice changes what it shows",
                [
                    "MacButton": [.body: 4],
                    "MacMenuOpener": [.body: 4],
                ]
            ),
            (
                "the control draws again when the window's active state changes during the interaction",
                [
                    "MacCheckbox": [.body: 2],
                    "MacSortCriteria": [.body: 2],
                    "MacSortPill": [.body: 2],
                ]
            ),
        ]
    )
}
