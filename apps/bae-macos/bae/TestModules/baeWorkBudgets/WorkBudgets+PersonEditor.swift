import BaeKitViews

/// The budgets of the actions in the person editor and its Link sheet that
/// the editor's opening, adding a name and saving do not cover.
extension WorkBudgets {
    static let personEditorLayoutQuestionTotals: [Interaction: Int] = [
        // The other names lay out again without the removed one's row.
        .personEditor(.removeOtherName): 15,
        // The added picture's tile joins the row, which moves the buttons
        // after it.
        .personEditor(.addPictureFromEditor): 43,
        // The removed picture's tile leaves the row.
        .personEditor(.removePictureFromEditor): 26,
        // The Main chip moves to the other tile.
        .personEditor(.useMainPictureFromEditor): 1,
        // The address opens outside the app.
        .personEditor(.openLinkedRecord): 0,
        // The same artists answer again.
        .personEditor(.searchLinkAgain): 0,
        .personEditor(.linkRecord): 0,
        .personEditor(.refuseLink): 0,
        .personEditor(.refusePersonSave): 0,
    ]

    static let personEditorExceptions = exceptions(
        of: .personEditor(.refusePersonSave),
        [
            (
                "Save turns off as its write starts and on again as core refuses it",
                ["PersonEditorSave": [.body: 2]]
            )
        ]
    )
}
