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
        // The menu lays out with its spinner, then with the sources.
        .personEditor(.openSourceMenu): 72,
        // The pop-up changes its size to the picked source's name.
        .personEditor(.pickSource): 18,
        // Both languages' texts take the same room.
        .personEditor(.changeEditLanguage): 0,
        // The menu lays out with its spinner, then with the sources.
        .personEditor(.openSourceMenuBeforeLanguage): 72,
        // The menu lays out with the line under its sources, and then
        // without it.
        .personEditor(.showSourceMenuBusy): 29,
        .personEditor(.hideSourceMenuBusy): 7,
        // The sheet lays out with the busy line in the spinner's place, and
        // then with the spinner again.
        .personEditor(.showLinkSearchBusy): 48,
        .personEditor(.hideLinkSearchBusy): 5,
        // The sheet lays out with the line under its matches, and then
        // without it.
        .personEditor(.showLinkBusy): 96,
        .personEditor(.hideLinkBusy): 6,
        .personEditor(.refusePersonSave): 0,
    ]

    static let personEditorExceptions =
        exceptions(
            of: .personEditor(.refusePersonSave),
            [
                (
                    "Save turns off as its write starts and on again as core refuses it",
                    ["PersonEditorSave": [.body: 2]]
                )
            ]
        )
        + exceptions(
            of: .personEditor(.refuseLink),
            [
                (
                    "Link turns off as its write starts and on again as core refuses it",
                    [
                        "MacButton": [.body: 2],
                        "PersonLinkSubmit": [.body: 2],
                        "PersonLinkWaitLine": [.body: 2],
                    ]
                )
            ]
        )
        + exceptions(
            of: .personEditor(.linkRecord),
            [
                (
                    "the linked records gain the new record's chip, and then the sheet over them closes",
                    ["MacLinkedRecords": [.body: 2]]
                )
            ]
        )
        + exceptions(
            of: .personEditor(.openSourceMenu),
            [
                (
                    "the menu shows its spinner, then the sources as they answer",
                    ["MacMenuFace": [.body: 2]]
                )
            ]
        )
        + exceptions(
            of: .personEditor(.openSourceMenuBeforeLanguage),
            [
                (
                    "the menu shows its spinner, then the sources as they answer",
                    ["MacMenuFace": [.body: 2]]
                ),
                (
                    "each of the three fields shows the Swedish text, and then the bio's pop-up lists its sources",
                    [
                        "MacPopUpButton": [.body: 4],
                        "MacSourceFieldMenu": [.body: 4],
                        "SourceFieldMenuReader": [.body: 4],
                    ]
                ),
            ]
        )
}
