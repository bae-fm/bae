extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the Sync
    /// and People pages.
    static let syncAndPeopleLayoutQuestionTotals: [Interaction: Int] = [
        .syncPage(.openSyncPage): 235,
        .syncPage(.showRestoreCode): 46,
        .syncPage(.retrySyncNow): 0,
        .syncPage(.openSystemSettings): 0,
        .syncPage(.openSystemSettingsRefused): 51,
        .syncPage(.signInToStorage): 34,
        .syncPage(.openResetScreen): 53,
        .syncPage(.openS3KeySheet): 136,
        .syncPage(.openFolderPage): 0,
        .syncPage(.openFolderPageRefused): 40,
        .syncPage(.openBrokenFolderPage): 40,
        .syncPage(.dismissKeyLine): 0,
        // The Details button's error box answers as it opens the alert.
        .syncPage(.openKeyFailureDetails): 8,
        .syncPage(.leaveSyncPage): 0,
        .syncPage(.countDown): 0,
        .syncPage(.closeS3KeySheet): 0,
        .syncPage(.dismissUndoneSetup): 0,
        // The failure's notice takes its place in the status's box.
        .syncPage(.signInRefused): 61,
        // The closing screen and then the restore screen take the window.
        .syncPage(.enterRestoreCode): 177,
        // Back and Reset lay out the library that opens, and its Settings.
        .syncPage(.leaveRestoreScreen): 970,
        .syncPage(.resetFromCloud): 1046,
        // The menu closes and the address under the row changes.
        .syncPage(.changeServedNetwork): 59,
        .syncPage(.changeServingPort): 0,
        // The line that says which numbers are ports comes under the row, which
        // gets taller, and goes again.
        .syncPage(.refuseServingPort): 41,
        // The words about forwarding a port leave once there is an address.
        .syncPage(.changeExternalAddress): 22,
        .syncPage(.refuseExternalAddress): 8,
        .syncPage(.leaveRefusedExternalAddress): 8,
        .syncPage(.failServingPort): 0,
        .syncPage(.retryServing): 0,
        .peoplePage(.openPeopleAndDevices): 193,
        // The case runs in a launch of its own (PersonRenameSheetTests).
        .peoplePage(.openRenameProfile): 323,
        .peoplePage(.openInviteSheet): 397,
        // The failure's notice takes its place over the page's sections, which
        // move down and answer again.
        .peoplePage(.openInviteWithNoStorage): 170,
        // The page's form is made anew as it takes the place of the centred
        // notice.
        .peoplePage(.retryPeopleRead): 152,
        .peoplePage(.choosePicture): 47,
        .peoplePage(.removePicture): 208,
        .peoplePage(.declineDevice): 134,
        .peoplePage(.openClosedRequest): 135,
        .peoplePage(.retryCutOffConfirmation): 0,
        .peoplePage(.openPerson): 115,
        .peoplePage(.openDevices): 81,
        .peoplePage(.openRemovedDevices): 16,
        .peoplePage(.openAddDevice): 199,
        .peoplePage(.closeAddDevice): 0,
        .peoplePage(.escapeAddDevice): 0,
        .peoplePage(.approveDevice): 52,
        .peoplePage(.closeInviteCode): 0,
        .peoplePage(.escapeInviteCode): 0,
        .peoplePage(.saveProfileName): 7,
        .peoplePage(.changeHistorySharing): 36,
        .peoplePage(.askToRemoveDevice): 29,
        .peoplePage(.removeDevice): 12,
        .peoplePage(.changeRole): 15,
        .peoplePage(.askToRemovePerson): 0,
        .peoplePage(.removePerson): 131,
        // the Library page under this one lays out too: 19 are its People and
        // devices value's
        .peoplePage(.dismissAdminChange): 174,
        .peoplePage(.dismissRefusedInvite): 0,
        // The Details button's error box answers as it opens the alert.
        .peoplePage(.showHeldInviteDetails): 8,
        .peoplePage(.openUnreadableInvite): 330,
        .peoplePage(.failCancelAndReadOfInvite): 436,
        .peoplePage(.closeJoinRequest): 0,
        .peoplePage(.declineJoinRequest): 0,
        .peoplePage(.approveJoinRequest): 0,
        // The code's sheet takes the form's place and is measured, and again
        // as its read answers with the invite.
        .peoplePage(.createInviteWithReturn): 128,
        // The refusal's notice grows the sheet, whose fields answer again.
        .peoplePage(.refuseInvite): 177,
        .peoplePage(.createInvite): 128,
        // The note takes the key fields' place, and the sheet is measured
        // again.
        .peoplePage(.useMyKey): 155,
        .peoplePage(.useTheirKey): 236,
        .peoplePage(.copyInviteCode): 0,
        .peoplePage(.askToCancelInvite): 0,
        .peoplePage(.keepInvite): 0,
        // The code's sheet answers once more as it closes.
        .peoplePage(.cancelInvite): 3,
    ]
}
