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
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 36, .alignment: 29,
                    ],
                    "MacActivityButton": [.size: 58, .alignment: 29],
                    "MacAvatarButton": [.alignment: 29],
                    "MacButton": [.alignment: 29],
                    "MacMenuOpener": [.alignment: 29],
                    "MacSearchField": [.alignment: 29],
                    "MacSectionTabs": [
                        .size: 8, .placement: 4, .alignment: 29,
                    ],
                    "MacTitleBar": [.placement: 6, .alignment: 12],
                ]
            ),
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
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 62, .placement: 31, .alignment: 93,
                    ],
                    "MacMainWindowContainer": [.placement: 31, .alignment: 62],
                    "MainWindowChrome": [.placement: 31, .alignment: 62],
                    "MainWindowRoot": [.placement: 31],
                ]
            ),
        ]
    )
}
