import BaeKitViews

extension WorkBudgets {
    static let openRenameLibraryTurns = TurnException(
        interaction: .openRenameLibrary,
        turns: 3,
        reason:
            "the window lays out once more as the sheet attaches and the keyboard focus moves into its field; some runs lay out in two turns"
    )

    static let openRenameLibraryExceptions = exceptions(
        of: .openRenameLibrary,
        [
            (
                "the library's window reads the sheet's state in MainWindowRoot, so the whole window draws once more as the sheet attaches",
                [
                    "MacMainWindow": [.body: 2],
                    "MacMainWindowContainer": [.body: 2],
                    "MacNowPlayingBar": [.body: 2],
                    "MacNowPlayingBarContainer": [.body: 2],
                    "MacPlayPause": [.body: 2],
                    "MacSearchField": [.body: 2],
                    "MacShuffleButton": [.body: 2],
                    "MacTitleBar": [.body: 2],
                    "MacTransport": [.body: 2],
                    "MacVolumeSlider": [.body: 2],
                    "MainWindowChrome": [.body: 2],
                    "MainWindowRoot": [.body: 2],
                    "NowPlayingQueueButtonContainer": [.body: 2],
                    "PlayPauseControl": [.body: 2],
                    "PlaybackFailureAlert": [.body: 2],
                    "PlaybackProgressView": [.body: 2],
                    "QueueAddBadge": [.body: 2],
                ]
            ),
            (
                "the sheet's views draw again as AppKit moves the keyboard focus into the name field and the field shows the library's name",
                [
                    "BoxedField": [.body: 11],
                    "FieldColumn": [.body: 8],
                    "MacButton": [.body: 6],
                    "MacIconButton": [.body: 8],
                    "MacSheet": [.body: 8],
                    "MacSheetFooter": [.body: 4],
                    "MacTextField": [.body: 8],
                    "ModalHosted": [.body: 9],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "RenameLibrarySheet": [.body: 8],
                ]
            ),
        ]
    )
}
