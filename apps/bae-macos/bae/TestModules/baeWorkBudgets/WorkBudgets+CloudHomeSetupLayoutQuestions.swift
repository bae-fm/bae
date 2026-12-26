extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of setting up
    /// a cloud home and of the restore code it makes.
    static let cloudHomeSetupLayoutQuestionTotals: [Interaction: Int] = [
        .restoreCode(.copy): 0,
        .restoreCode(.print): 0,
        .restoreCode(.copyScanCode): 0,
        // The setup sheet's frame of at most its window's height asks 2 of the
        // questions of setUpS3, pressReturnInField, setUpAgain, signInAgain,
        // lookAgain, setUpFolder, openFolder, openUnreadableFolder, goUp and
        // leaveNameField.
        .cloudHomeSetup(.chooseProvider): 0,
        .cloudHomeSetup(.continueToProvider): 262,
        // The list's rows come back, and MacRadioRows counts each of them
        // beside the row's own views.
        .cloudHomeSetup(.leaveProviderScreen): 296,
        .cloudHomeSetup(.cancelSignIn): 296,
        .cloudHomeSetup(.closeProviderList): 0,
        .cloudHomeSetup(.setUpS3): 313,
        .cloudHomeSetup(.finishSetup): 60,
        .cloudHomeSetup(.escapeRestoreCode): 0,
        .cloudHomeSetup(.finishSetupBeforeTheCode): 188,
        .cloudHomeSetup(.cancelSetup): 88,
        .cloudHomeSetup(.setUpAgain): 277,
        .cloudHomeSetup(.pressReturnInField): 313,
        .cloudHomeSetup(.pressSetUpOff): 0,
        .cloudHomeSetup(.signInAgain): 387,
        .cloudHomeSetup(.lookAgain): 307,
        .cloudHomeSetup(.setUpFolder): 367,
        .cloudHomeSetup(.closeOneProvider): 0,
        .cloudHomeSetup(.continueToFailedList): 313,
        .cloudHomeSetup(.chooseFolder): 6,
        .cloudHomeSetup(.openFolder): 341,
        .cloudHomeSetup(.openUnreadableFolder): 369,
        .cloudHomeSetup(.goUp): 291,
        .cloudHomeSetup(.leaveNameField): 37,
        // The person's menu closes and the list of providers' sheet opens.
        // MacRadioRows counts each provider's row beside the row's own views.
        .openCloudHomeSetupFromPersonMenu: 419,
        .askForCloudHomeFromPersonMenu: 140,
        .closeCloudHomeFirst: 0,
        .openSetupFromCloudHomeFirst: 320,
        // MacRadioRows counts each provider's row beside the row's own views.
        .libraryPane(.openCloudHomeSetup): 373,
    ]
}
