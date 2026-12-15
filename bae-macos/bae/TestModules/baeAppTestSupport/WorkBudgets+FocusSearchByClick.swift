import BaeKitViews

extension WorkBudgets {
    static let focusSearchByClickTurns = TurnException(
        interaction: .focusSearchByClick,
        turns: 22,
        reason:
            "the field's keyboard focus and the text caret lay the window out in turn after turn as the field takes the keyboard"
    )
}
