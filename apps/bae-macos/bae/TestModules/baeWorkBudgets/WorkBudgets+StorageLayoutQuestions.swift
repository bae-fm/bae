extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the
    /// Storage Manager and of the storage actions.
    static let storageLayoutQuestionTotals: [Interaction: Int] = [
        .storageAction(.pinRelease): 371,
        .storageAction(.cancelPinning): 147,
        .storageAction(.askToUnpinRelease): 32,
        .storageAction(.askToMoveReleaseToCloud): 32,
        // Three runs gave 182 and one gave 199.
        .storageAction(.confirmUnpinRelease): 199,
        .storageAction(.confirmMoveReleaseToCloud): 212,
        .storageAction(.retryFailedPin): 417,
        .storageAction(.retryWaitingPin): 417,
        .storageAction(.revealOriginal): 0,
        .storageAction(.showPinFailureDetails): 8,
        .storageAction(.cancelFailedMove): 47,
        .storageAction(.askWhereToMoveToThisMac): 0,
        .storageAction(.askWhereToExport): 0,
        .storageAction(.askWhichFormat): 0,
        .storageAction(.sortFiles): 0,
        .storageAction(.showSortedFiles): 0,
        .storageAction(.reverseFileSort): 0,
        .storageAction(.scrollFiles): 0,
        .storageAction(.retryFiles): 0,
        .storageAction(.closeSheet): 0,
        .storageAction(.readNewFiles): 0,
        .storageAction(.advanceUpload): 0,
        .storageAction(.loseRelease): 38,
        // The release list and its table are counted views of their own, so
        // that a new list runs neither the window nor its toolbar, and their
        // layouts add up to 36 questions to each Storage Manager case.
        .storageManager(.selectRelease): 164,
        .storageManager(.selectAnotherRelease): 75,
        .storageManager(.selectNextRelease): 75,
        .storageManager(.selectFile): 63,
        .storageManager(.selectNextFile): 47,
        .storageManager(.selectPreviousFile): 47,
        .storageManager(.arrowPastShownFiles): 47,
        .storageManager(.arrowAtLastFile): 0,
        .storageManager(.selectFileBeforeAnswer): 63,
        .storageManager(.selectFileWithDetailsOpen): 47,
        .storageManager(.selectUnreadableFile): 92,
        .storageManager(.retryUnreadFile): 57,
        .storageManager(.retryUnreadRelease): 64,
        .storageManager(.selectReleaseWithStalledFiles): 105,
        .storageManager(.takeFileShare): 0,
        .storageManager(.cancelPin): 1,
        .storageManager(.cancelUpload): 1,
        .storageManager(.cancelFailedPin): 1,
        .storageManager(.cancelFailedMove): 1,
        .storageManager(.retryPin): 146,
        .storageManager(.revealOriginal): 0,
        .storageManager(.revealGoneOriginal): 0,
        // *Select a release* takes the release's place inside the inspector's
        // contents, which stay on screen with its read: the contents' layout
        // answers 11 questions, and *Select a release* 14.
        .storageManager(.extendSelectionByArrow): 25,
        .storageManager(.shiftClickRelease): 25,
        .storageManager(.commandClickRelease): 86,
        .storageManager(.typeInList): 0,
        .storageManager(.takeOutRelease): 75,
        .storageManager(.deselectReleases): 25,
        .storageManager(.selectAll): 25,
        .storageManager(.openRowMenuWhileCoreReads): 0,
        // The inspector's contents, which hold its read, answer 16 questions
        // around *Select a release*.
        .storageManager(.showInspector): 133,
        .storageManager(.hideInspector): 86,
        .storageManager(.pressOffToolbar): 0,
        .storageManager(.askToMoveToCloud): 98,
        .storageManager(.confirmMoveToCloud): 98,
        .storageManager(.closeRestoreSheetWhileRetrying): 1,
        .storageManager(.pinRelease): 1,
        .storageManager(.askToUnpin): 98,
        .storageManager(.confirmUnpin): 98,
        // Core's queue answers the press: the footer draws the upload queue's
        // hold in place of its rate, or its rate again, and turns its control.
        .storageManager(.pauseUploads): 30,
        .storageManager(.resumeUploads): 35,
        // The Details button's error box answers as it opens the alert.
        .storageManager(.showExportFailureDetails): 8,
        // The inspector lays out as the cancelled entry leaves it.
        .storageManager(.cancelFailedExport): 1,
        .storageManager(.refusePin): 0,
        .storageManager(.cancelMoveToCloud): 0,
        .storageManager(.refuseMoveToCloud): 0,
        .storageManager(.refuseUnpin): 0,
        .storageManager(.refuseMoveToThisMac): 0,
        .storageManager(.cancelTransitions): 0,
        .storageManager(.moveToThisMac): 0,
        .storageManager(.exportReleases): 0,
        .storageManager(.editSaveFormats): 0,
        // Named runs count 611 for the one row left on screen, and CI's runs
        // of the whole target count 660: there the list's table and the
        // hairlines each count 11 more, and the rows' cells count the same.
        .storageManager(.filterByText): 660,
        // Three repeats give 998 each time for the two rows left on screen.
        .storageManager(.showCloudReleases): 998,
        // Three repeats give 1894 each time for the four rows on screen.
        .storageManager(.sortBySize): 1894,
        // The rows stay, and the alert is a window of its own.
        .storageManager(.showCloudReleasesThatCannotBeRead): 0,
        .storageManager(.reportFailedListRead): 0,
        // The table takes the notice's place, and its four rows answer as
        // their cells are made.
        .storageManager(.retryFailedList): 1168,
        // The footer lays out the download queue's part.
        .storageManager(.startDownload): 48,
        // The two rows the step brings into view answer as their cells are made.
        .storageManager(.scrollList): 782,
        // The chip's native fill takes the upload's progress.
        .storageManager(.advanceUpload): 0,
        // The cells of the narrowed column (32) and of the release column
        // (56), which takes its width, answer again.
        .storageManager(.fitColumn): 88,
        // The fitted width is the one the release column shows, so no cell
        // answers again.
        .storageManager(.fitReleaseColumn): 0,
        // The one row's cells answer again as the release column widens and
        // moves the columns after it.
        .storageManager(.widenReleaseColumn): 14,
        // The four rows' cells answer again as the column narrows, and as
        // the release column takes its width once the person lets go.
        .storageManager(.dragColumn): 88,
        // The release column takes back the width it showed before any cell
        // answers.
        .storageManager(.narrowReleaseColumn): 0,
        // The four rows' cells answer again as the release column widens and
        // moves the columns after it.
        .storageManager(.widenDraggedReleaseColumn): 56,
        // The release column takes the hidden column's width.
        .storageManager(.hideColumn): 56,
        // The footer's native label takes the new rate.
        .storageManager(.showUploadRate): 0,
        // The footer draws the upload queue's hold in place of its rate.
        .storageManager(.holdUploads): 33,
        // The alert is a window of its own.
        .storageManager(.refusePause): 0,
        // The case counts in the active app, inside a key focus scope.
        // Repeats give the same count.
        .storageAction(.manageStorage): 409,
    ]
}
