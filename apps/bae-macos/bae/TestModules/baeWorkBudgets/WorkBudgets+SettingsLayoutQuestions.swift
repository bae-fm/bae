extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of Settings.
    static let settingsLayoutQuestionTotals: [Interaction: Int] = [
        .showLibraryFolderRefused: 0,
        .clearStorageCache: 0,
        // The count includes the pop-up's menu panel, which lays out as it
        // opens and closes.
        .chooseStorageCacheLimit: 29,
        .toggleAskBeforeUnpinning: 2,
        .retryStorageRead: 101,
        .addSettingsFilenameValue: 97,
        .addSettingsFolderValue: 94,
        .saveFormat(.add): 1105,
        .saveFormat(.askToDelete): 45,
        .askToDisableSettingsCast: 0,
        .askToDisableSettingsDiscogs: 0,
        .cancelDisableSettingsDiscogs: 0,
        .changeSettingsAccent: 11,
        .changeSettingsCastFormat: 36,
        .changeSettingsDownloadLimit: 36,
        .changeSettingsLoudness: 0,
        .refuseSettingsLoudness: 0,
        .replaceSettingsLoudness: 0,
        // The Port row draws its draft field through MacPortField, a view
        // that counts its own layout questions.
        .changeSettingsMcpPort: 7,
        .saveFormat(.changeBitDepth): 236,
        .saveFormat(.changeBitrate): 236,
        .saveFormat(.changeCodec): 409,
        .saveFormat(.changeCodecStoringName): 61,
        .saveFormat(.changeCodecRefusingName): 179,
        .changeSettingsSideCountdown: 36,
        .changeSettingsSubsonicName: 0,
        .leaveSettingsSubsonicName: 0,
        .changeSettingsSubsonicNetwork: 43,
        // The pane lays out again when the status answer marks the password
        // saved.
        .changeSettingsSubsonicPassword: 8,
        .changeSettingsSubsonicPort: 0,
        .leaveSettingsSubsonicPort: 0,
        .pauseInSettingsSubsonicPort: 0,
        .changeSettingsTheme: 36,
        // The library's window asks 11 beside the pane's 36.
        .changeSettingsThemeBesideTheLibrary: 47,
        .changeSettingsTone: 29,
        .changeSettingsUploadLimit: 36,
        // The form lays out again as the check returns, after the saved
        // status arrived.
        .checkSettingsDiscogsKey: 99,
        .checkSettingsDiscogsKeyWhileReading: 27,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .saveFormat(.close): 112,
        // The receiver row lays out when playback stops. The form lays out
        // again when the preference update removes the two Cast sections.
        // 12 of them go to the line under the receiver's name, a view of its
        // own.
        .confirmDisableSettingsCast: 59,
        .confirmDisableSettingsDiscogs: 130,
        .copySettingsSubsonicAddress: 0,
        // The popover's sentences answer their words' width, narrower than
        // the popover's column, and SwiftUI then asks about them at that
        // width too.
        .openSettingsInfoTip: 102,
        .openSettingsInfoTipLink: 0,
        .openSettingsServerFailureDetails: 8,
        .copySettingsMcpToken: 17,
        .openSettingsSubsonicNetworkMenu: 49,
        .leaveSettingsSubsonicEmptiedPassword: 0,
        .checkSettingsForUpdates: 0,
        .chooseSettingsPaneByArrowKey: 145,
        .clearSettingsFilename: 32,
        .deleteSettingsFilenameValue: 97,
        .forwardDeleteSettingsFilenameValue: 97,
        .undoSettingsFilename: 27,
        .saveFormat(.delete): 137,
        .disableSettingsCast: 2,
        // 12 of them go to the line under the receiver's name, a view of its
        // own.
        .disconnectSettingsReceiver: 86,
        .enableSettingsCast: 38,
        // The count includes what the Discogs notice adds: as one more view of
        // the pane's stack, it has the stack ask the logo and the button more.
        .openAboutSettings: 42,
        .openAppearanceSettings: 208,
        // The port field is a counted MacPortField, which SwiftUI asks 32
        // questions as it lays out the pane.
        .openAutomationSettings: 171,
        .openImportSettings: 317,
        // MacRadioRows counts each loudness choice's row beside the row's own
        // views.
        .openPlaybackSettings: 202,
        // The rows are the one format and its Add button, the file and folder
        // name fields, each with its preview, and the three extras.
        .openSaveAsSettings: 194,
        .saveFormat(.open): 978,
        .openSubsonicSettings: 132,
        .openTransfersSettings: 118,
        // 30 of them go to the line and the spinner of the receiver's row,
        // views of their own so that the connection's end draws nothing.
        .playOnSettingsReceiver: 102,
        .playOnReceiverWhileItsOwnerDecides: 110,
        .refuseAlbumDetail: 84,
        .refuseSettingsMcp: 52,
        .refuseSettingsTokenCopy: 0,
        .retryMcpStatusRead: 0,
        .rejectSettingsDiscogsKey: 44,
        .saveFormat(.rename): 953,
        .saveFormat(.keepCodec): 39,
        .saveFormat(.keepBitrate): 29,
        .saveFormat(.leaveName): 0,
        .saveFormat(.failRename): 0,
        .saveFormat(.refuseName): 1277,
        // The form lays out again as the save returns, after the saved
        // status arrived.
        .saveSettingsDiscogsKey: 99,
        .showSettingsReceiverDetails: 106,
        .toggleSettingsCoverFile: 53,
        .toggleSettingsDiscogs: 2,
        .toggleSettingsDownloads: 13,
        .toggleSettingsEmbedCover: 59,
        .toggleSettingsIdentify: 2,
        .toggleSettingsLoudnessTags: 53,
        .toggleSettingsMcp: 2,
        .toggleSettingsMcpWhileSaving: 2,
        .toggleSettingsMusicBrainz: 2,
        .toggleSettingsRestorePlayback: 2,
        .toggleSettingsSidePause: 2,
        .toggleSettingsSubsonic: 65,
        .toggleSettingsUploads: 13,
        .typeSettingsFilename: 132,
        .typeSettingsFolderName: 132,
        .libraryPane(.openRenameLibrary): 111,
        // the Name row's new value (8) and its button, which the value takes
        // room beside (7)
        .libraryPane(.renameLibrary): 15,
        .libraryPane(.refuseRenameLibrary): 92,
        .libraryPane(.cancelRenameWhileSaving): 0,
        .libraryPane(.showLibraryFolder): 0,
        .libraryPane(.dismissLibraryAdminChange): 19,
        .libraryPane(.refuseDismissLibraryAdminChange): 52,
        .libraryPane(.chooseAlbumRatingSystem): 33,
        .libraryPane(.chooseTrackRatingSystem): 33,
    ]
}
