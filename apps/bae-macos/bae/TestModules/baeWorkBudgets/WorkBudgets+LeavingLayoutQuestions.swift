extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of leaving a
    /// screen while its work runs.
    static let leavingLayoutQuestionTotals: [Interaction: Int] = [
        .leaving(.closeStorageSheetWhileMoving): 0,
        .leaving(.closeAlbumPageWhilePinning): 0,
        .leaving(.closeAlbumPageWhileSavingTrack): 39,
        .leaving(.closeAlbumPageWhileSavingHeart): 0,
        .leaving(.closeAlbumPageWhileOpeningEditor): 0,
        .leaving(.leaveImportPaneWhileSavingKey): 213,
        .leaving(.leaveAutomationPaneWhileSaving): 210,
        .leaving(.switchMcpWhileRotatingToken): 26,
        .leaving(.closeSaveFormatWhileRenaming): 0,
        .leaving(.closeSaveFormatAsTheNameIsRefused): 0,
        // the Name row's value lays out as the library's name arrives (14),
        // and so does its button, which the name takes room beside (7)
        .leaving(.openSettingsPageWhileRenaming): 145,
        .leaving(.closeInviteCodeWhileCancelling): 0,
        .leaving(.leavePeoplePaneWhileInviting): 241,
        .leaving(.leavePeoplePaneWhileRenaming): 241,
        .leaving(.failARoleChangeAfterLeavingThePeoplePane): 0,
        // The closing screen lays out, then the welcome chooser that replaces
        // it. The closing screen and its container each answer seven of these
        // questions.
        .leaving(.failARoleChangeAsTheLibraryCloses): 258,
        .leaving(.answerPictureChangesInTurn): 9,
        .leaving(.refuseACutOffAfterLeavingThePeoplePane): 0,
        .leaving(.removeADeviceAfterLeavingThePeoplePane): 0,
        .leaving(.failADeviceRemovalAfterLeavingThePeoplePane): 0,
        .leaving(.failAPersonSaveAfterClosingTheEditor): 0,
        .leaving(.submitALibraryRename): 0,
    ]
}
