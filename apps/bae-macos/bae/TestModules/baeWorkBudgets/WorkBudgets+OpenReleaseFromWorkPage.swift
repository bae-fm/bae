extension WorkBudgets {
    static let openReleaseFromWorkPageTurns = TurnException(
        interaction: .personAndWorkPages(.openReleaseFromWorkPage),
        turns: 7,
        reason:
            "the window lays out as the album's page takes the work's place in the grid and as each cover and read answers"
    )
}
