/// The window lays out in more turns than the default as the open library's removal closes it.
extension WorkBudgets {
    static let removeOpenLibraryTurns = TurnException(
        interaction: .removeOpenLibrary,
        turns: 3,
        reason:
            "the menu's closing and the library's close lay the window out in turns of their own"
    )

    static let removeOpenLibraryExceptions: [Exception] = []
}
