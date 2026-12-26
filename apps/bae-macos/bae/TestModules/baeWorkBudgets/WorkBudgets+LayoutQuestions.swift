/// The size, placement and alignment questions SwiftUI may ask all the views
/// together for the first time in each interaction, as many as it asks on the
/// run's fixture. An
/// interaction that opens one of bae's menus counts its panel's questions
/// too: the panel's content answers once as the menu measures it and once
/// at the panel's size.
extension WorkBudgets {
    static let layoutQuestionTotals: [Interaction: Int] =
        [
            importLayoutQuestionTotals,
            castPickerQuestionTotals,
            librarySearchLayoutQuestionTotals,
            appLifecycleQuestionTotals,
            syncAndPeopleLayoutQuestionTotals,
            libraryOpeningLayoutQuestionTotals,
            mainWindowLayoutQuestionTotals,
            playbackLayoutQuestionTotals,
            queueAndPlaylistsLayoutQuestionTotals,
            historyLayoutQuestionTotals,
            pictureLayoutQuestionTotals,
            releaseEditorLayoutQuestionTotals,
            storageLayoutQuestionTotals,
            leavingLayoutQuestionTotals,
            welcomeLayoutQuestionTotals,
            cloudHomeSetupLayoutQuestionTotals,
            settingsLayoutQuestionTotals,
            libraryGridLayoutQuestionTotals,
            albumDetailLayoutQuestionTotals,
            personAndWorkPagesLayoutQuestionTotals,
            personSheetLayoutQuestionTotals,
            personEditorLayoutQuestionTotals,
        ]
        .reduce([:]) { totals, more in
            totals.merging(more) { _, _ in
                preconditionFailure(
                    "an interaction has two budgets of questions"
                )
            }
        }
}
