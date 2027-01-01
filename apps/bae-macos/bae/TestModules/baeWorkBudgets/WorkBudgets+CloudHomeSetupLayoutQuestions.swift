extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of setting up
    /// a cloud home and of the restore code it makes.
    static let cloudHomeSetupLayoutQuestionTotals: [Interaction: Int] = [
        .restoreCode(.copy): 0,
        .restoreCode(.print): 0,
        .restoreCode(.copyScanCode): 0,
        .cloudHomeSetup(.chooseProvider): 0,
        .cloudHomeSetup(.continueToProvider): 262,
        // The list's rows come back, and MacRadioRows counts each of them
        // beside the row's own views.
        .cloudHomeSetup(.leaveProviderScreen): 346,
        .cloudHomeSetup(.cancelSignIn): 346,
        .cloudHomeSetup(.closeProviderList): 0,
        // Three repeats of the case give this count each time.
        .cloudHomeSetup(.setUpS3): 311,
        .cloudHomeSetup(.finishSetup): 60,
        .cloudHomeSetup(.escapeRestoreCode): 0,
        .cloudHomeSetup(.finishSetupBeforeTheCode): 188,
        .cloudHomeSetup(.cancelSetup): 88,
        .cloudHomeSetup(.setUpAgain): 275,
        .cloudHomeSetup(.pressReturnInField): 311,
        .cloudHomeSetup(.pressSetUpOff): 0,
        .cloudHomeSetup(.signInAgain): 385,
        .cloudHomeSetup(.lookAgain): 305,
        .cloudHomeSetup(.setUpFolder): 365,
        .cloudHomeSetup(.setUpFolderThatFails): 312,
        .cloudHomeSetup(.setUpThisMac): 332,
        .cloudHomeSetup(.setUpThisMacThatFails): 250,
        .cloudHomeSetup(.cancelThisMacSetup): 90,
        .cloudHomeSetup(.continueToFailedList): 313,
        .cloudHomeSetup(.chooseFolder): 6,
        .cloudHomeSetup(.openFolder): 339,
        .cloudHomeSetup(.openUnreadableFolder): 367,
        .cloudHomeSetup(.goUp): 289,
        .cloudHomeSetup(.leaveNameField): 35,
        // The person's menu closes and the list of providers' sheet opens.
        // MacRadioRows counts each provider's row beside the row's own views.
        .cloudHomeSetup(.openCloudHomeSetupFromPersonMenu): 478,
        .cloudHomeSetup(.askForCloudHomeFromPersonMenu): 140,
        .cloudHomeSetup(.closeCloudHomeFirst): 0,
        .cloudHomeSetup(.openSetupFromCloudHomeFirst): 367,
        // MacRadioRows counts each provider's row beside the row's own views.
        .libraryPane(.openCloudHomeSetup): 432,
    ]
}
