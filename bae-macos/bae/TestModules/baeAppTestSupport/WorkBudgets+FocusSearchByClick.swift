import BaeKitViews

extension WorkBudgets {
    static let focusSearchByClickTurns = TurnException(
        interaction: .focusSearchByClick,
        turns: 22,
        reason:
            "the field's keyboard focus and the text caret lay the window out in turn after turn as the field takes the keyboard"
    )

    static let focusSearchByClickExceptions = exceptions(
        of: .focusSearchByClick,
        [
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 48, .placement: 24, .alignment: 72,
                    ],
                    "MacMainWindowContainer": [.placement: 24, .alignment: 48],
                    "MainWindowChrome": [.placement: 24, .alignment: 48],
                    "MainWindowRoot": [.placement: 24],
                ]
            )
        ]
    )
}
