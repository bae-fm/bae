/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .albumDetail(.openAlbumDetail),
        turns: 4,
        reason:
            "the library lays out after selection and again when the page is ready. The grid then measures and places the detail, and the decoded cover updates its layout"
    )
}
