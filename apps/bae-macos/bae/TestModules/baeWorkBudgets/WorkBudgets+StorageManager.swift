import BaeKitViews

/// Actions the person can take in the Storage Manager window.
enum StorageManagerInteraction: Hashable, Sendable {
    /// A click on a release's row selects it and shows it in the inspector.
    case selectRelease
    /// A click on another release's row moves the selection and the
    /// inspector to it.
    case selectAnotherRelease
    /// Down moves the selection to the next release.
    case selectNextRelease
    /// A click on a file in the inspector selects it and shows its details
    /// under the list.
    case selectFile
    /// Down in the file list selects the next file.
    case selectNextFile
    /// Up in the file list selects the file before.
    case selectPreviousFile
    /// Down on the lowest file the list shows scrolls the list to the next.
    case arrowPastShownFiles
    /// Down on the last file does nothing.
    case arrowAtLastFile
    /// A click on a second file before core answers for the first shows the
    /// second file's details alone.
    case selectFileBeforeAnswer
    /// A click on a second file while the first one's details show keeps them
    /// until core answers for the second.
    case selectFileWithDetailsOpen
    /// A click on a second file, which core cannot read, puts why in the place
    /// of the first one's details.
    case selectUnreadableFile
    /// Retry under the file list reads the file whose read failed again and
    /// shows its details.
    case retryUnreadFile
    /// Retry in the place of a release that could not be read reads it again
    /// and shows its files.
    case retryUnreadRelease
    /// A click on a release's row shows its files, one that waits to upload
    /// and one whose move to the cloud failed.
    case selectReleaseWithStalledFiles
    /// A file's upload moves on, and its ring with it.
    case takeFileShare
    /// Cancel on a running pin ends the download.
    case cancelPin
    /// Cancel on an upload ends the release's move.
    case cancelUpload
    /// Cancel on a failed pin takes it off the queue.
    case cancelFailedPin
    /// Cancel upload on a failed move to the cloud ends the move.
    case cancelFailedMove
    /// Retry on a failed pin queues the download again.
    case retryPin
    /// Shift-Down adds the next release to the selection.
    case extendSelectionByArrow
    /// Shift-click selects the releases up to the clicked one.
    case shiftClickRelease
    /// Command-click adds a release to the selection.
    case commandClickRelease
    /// A letter typed in the list, which selects nothing.
    case typeInList
    /// Command-click takes a release out of the selection.
    case takeOutRelease
    /// A click below the last release selects none.
    case deselectReleases
    /// Command-A selects every release the list shows.
    case selectAll
    /// The toolbar's Inspector button shows the inspector.
    case showInspector
    /// The toolbar's Inspector button hides the inspector.
    case hideInspector
    /// With no library open, presses on the toolbar's off controls and
    /// typing at its off field do nothing.
    case pressOffToolbar
    /// Clicks and a right click that come before core answers for the
    /// selection open a row's menu, which takes its actions from core's
    /// answer.
    case openRowMenuWhileCoreReads
    /// Move to cloud in a row's menu asks before it moves the release.
    case askToMoveToCloud
    /// Move to cloud on the question moves the release.
    case confirmMoveToCloud
    /// Retry on the restore sheet, then the sheet closes once the upload no
    /// longer waits, and core refuses the retry.
    case closeRestoreSheetWhileRetrying
    /// Pin in a row's menu queues the release's files to download.
    case pinRelease
    /// Unpin in a row's menu asks before it removes the release's files.
    case askToUnpin
    /// Unpin on the question unpins the release.
    case confirmUnpin
    /// Pause in the footer pauses uploads.
    case pauseUploads
    /// Resume in the footer resumes uploads.
    case resumeUploads
    /// Typing in the Filter field narrows the list to the releases that
    /// library search finds for the text.
    case filterByText
    /// Cloud in the toolbar shows the uploaded releases.
    case showCloudReleases
    /// A click on the Size heading sorts the releases by size.
    case sortBySize
    /// Details on a failed export's notice opens the error behind it.
    case showExportFailureDetails
    /// Cancel this export, on a failed export's row or on its notice, takes the
    /// entry off the queue.
    case cancelFailedExport
    /// Pin in a row's menu, which core refuses, shows why in an alert.
    case refusePin
    /// Cancel on the Move to cloud question.
    case cancelMoveToCloud
    /// Move to cloud on the question, for releases core refuses one of, or for
    /// releases that no longer offer it.
    case refuseMoveToCloud
    /// Unpin on the question, for a release that no longer offers it.
    case refuseUnpin
    /// Move to This Mac… on a folder, for a release that no longer offers it.
    case refuseMoveToThisMac
    /// Cancel in the menu of releases that are moving.
    case cancelTransitions
    /// Move to This Mac… in a row's menu asks for the folder.
    case moveToThisMac
    /// Export… in a row's menu asks for the folder.
    case exportReleases
    /// Edit formats… in the save panel opens Settings at Save as.
    case editSaveFormats
    /// Cloud in the toolbar, whose read fails, opens the error alert over
    /// the rows.
    case showCloudReleasesThatCannotBeRead
    /// A write whose read of the list fails opens the error alert.
    case reportFailedListRead
    /// Retry in the place of a list that could not be read reads it again.
    case retryFailedList
    /// A download starts, and the footer shows its queue.
    case startDownload
    /// A step of the scroll wheel over the list.
    case scrollList
    /// A release's upload goes on, and its chip fills.
    case advanceUpload
    /// A double-click on the edge after a heading fits its column.
    case fitColumn
    /// A double-click on the edge after the release column's heading, whose
    /// titles fit in the width the other columns leave.
    case fitReleaseColumn
    /// A double-click on that edge when a title needs more width than that.
    case widenReleaseColumn
    /// A drag of the edge after a heading narrows its column, and the
    /// release column takes what it leaves.
    case dragColumn
    /// A drag of the release column's edge to the left, past the width the
    /// other columns leave.
    case narrowReleaseColumn
    /// A drag of the release column's edge to the right.
    case widenDraggedReleaseColumn
    /// A choice in the headings' menu hides its column.
    case hideColumn
    /// The footer takes a new upload rate.
    case showUploadRate
    /// The footer takes the upload queue's new hold.
    case holdUploads
    /// Pause in the footer, which core refuses, opens the error alert.
    case refusePause
}

extension WorkBudgets {
    static let storageManagerTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .storageManager(.selectRelease),
            turns: 6,
            reason:
                "the window lays out as the selection changes, as core answers for it, and as the inspector opens the release and its files"
        ),
        TurnException(
            interaction: .storageManager(.selectReleaseWithStalledFiles),
            turns: 4,
            reason:
                "the window lays out as the selection changes, as core answers for it, and as the inspector opens the release and shows its files"
        ),
        TurnException(
            interaction: .storageManager(.selectAnotherRelease),
            turns: 4,
            reason:
                "the window lays out as the selection changes, as core answers for it, and as the inspector moves to the release and its files"
        ),
        TurnException(
            interaction: .storageManager(.selectNextRelease),
            turns: 4,
            reason:
                "the window lays out as core answers the key, as it answers for the selection, and as the inspector moves to the release and its files"
        ),
        TurnException(
            interaction: .storageManager(.commandClickRelease),
            turns: 4,
            reason:
                "the window lays out as the selection changes and again as core answers for it and the inspector asks for one release"
        ),
        TurnException(
            interaction: .storageManager(.takeOutRelease),
            turns: 4,
            reason:
                "the window lays out as the selection changes, as core answers for it, and as the inspector opens the release that is left and its files"
        ),
        TurnException(
            interaction: .storageManager(.filterByText),
            turns: 4,
            reason:
                "each typed character opens a new list, and the window lays out as the field takes it and again as the list and its count answer"
        ),
        TurnException(
            interaction: .storageManager(.showCloudReleases),
            turns: 4,
            reason:
                "the window lays out as the control takes the choice and as the new list and its count answer, which land in one turn or in turns of their own; repeats count 2 to 4"
        ),
        TurnException(
            interaction: .storageManager(.sortBySize),
            turns: 3,
            reason:
                "the window lays out as the heading shows the sort, and again as the sorted list and its count answer"
        ),
        TurnException(
            interaction: .storageManager(.retryFailedList),
            turns: 4,
            reason:
                "the window lays out as the button takes the press, as the table takes the notice's place, and again as the rows and the count answer"
        ),
    ]

    static let storageManagerExceptions: [[Exception]] =
        [
            exceptions(
                of: .storageManager(.closeRestoreSheetWhileRetrying),
                [
                    (
                        "Retry turns the sheet's Cancel and Retry off as the retry starts, before the sheet closes",
                        [
                            "MacButton": [.body: 2],
                            "MacSheetFooter": [.body: 2],
                            "RestoreFileSheet": [.body: 2],
                        ]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.showExportFailureDetails),
                [
                    (
                        "the Details button redraws for its pressed state and release",
                        ["MacBorderlessButtonStyle.Face": [.body: 2]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.sortBySize),
                [
                    (
                        "the list and its table hold the sort that the table's heading shows: they run as the heading takes the new sort and again as the sorted list replaces the old one",
                        [
                            "StorageListTable": [.body: 2],
                            "StorageReleaseList": [.body: 2],
                        ]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.retryFailedList),
                [
                    (
                        "the footer shows no summary until the count answers",
                        ["MacStorageFooter": [.body: 2]]
                    ),
                    (
                        "each of the four rows' seven cells draws its placeholder until the list's rows answer",
                        ["StorageListCell": [.body: 56]]
                    ),
                ]
            ),
            exceptions(
                of: .storageManager(.selectRelease),
                [
                    (
                        "the inspector builds its contents once the selection is the release and again as the release's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.takeOutRelease),
                [
                    (
                        "the inspector builds its contents once the selection is the one release left and again as the release's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.showInspector),
                [
                    (
                        "the Inspector button redraws as it is pressed, as it is released and as it turns on",
                        ["IconHoverButtonStyle.Hovering": [.body: 3]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.hideInspector),
                [
                    (
                        "the Inspector button redraws as it is pressed, as it is released and as it turns off",
                        ["IconHoverButtonStyle.Hovering": [.body: 3]]
                    )
                ]
            ),
        ]
        + [StorageManagerInteraction]([
            .selectNextFile, .selectPreviousFile, .arrowPastShownFiles,
        ])
        .map { interaction in
            exceptions(
                of: .storageManager(interaction),
                [
                    (
                        "the inspector draws again as the arrow selects the next file and as that file's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            )
        }
        + [
            exceptions(
                of: .storageManager(.selectReleaseWithStalledFiles),
                [
                    (
                        "the inspector builds its contents once the selection is the release and again as the release's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.selectFileBeforeAnswer),
                [
                    (
                        "the list draws as each of the two clicks moves its selection",
                        ["AccentSelectionList": [.body: 2]]
                    ),
                    (
                        "the inspector draws again as each click selects a file and as the second file's read answers",
                        ["StorageContentsInspector": [.body: 3]]
                    ),
                ]
            ),
            exceptions(
                of: .storageManager(.selectFile),
                [
                    (
                        "the inspector draws again as the file is selected and as the file's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.selectFileWithDetailsOpen),
                [
                    (
                        "the inspector draws again as the file is selected and as the file's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.selectUnreadableFile),
                [
                    (
                        "the inspector draws again as the file is selected and as the file's read fails",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.openRowMenuWhileCoreReads),
                [
                    (
                        "the two clicks change the selection twice: the window, its toolbar, the list and its table take each change",
                        [
                            "MacIconButton": [.body: 2],
                            "MacSegmentedControl": [.body: 2],
                            "MacStorageWindow": [.body: 2],
                            "StorageListTable": [.body: 2],
                            "StorageReleaseList": [.body: 2],
                        ]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.selectAnotherRelease),
                [
                    (
                        "the inspector takes the clicked release, then draws its contents as the release's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
            exceptions(
                of: .storageManager(.selectNextRelease),
                [
                    (
                        "the inspector takes the next release, then draws its contents as the release's read answers",
                        ["StorageContentsInspector": [.body: 2]]
                    )
                ]
            ),
        ]
        + [
            .askToMoveToCloud, .confirmMoveToCloud, .askToUnpin, .confirmUnpin,
        ]
        .map { interaction in
            exceptions(
                of: .storageManager(interaction),
                [
                    (
                        "the right click selects the row, and the inspector's transfer controls draw again as the selected release's read answers",
                        ["StorageTransferControls": [.body: 4]]
                    )
                ]
            )
        }
}
