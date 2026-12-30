extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of Settings.
    static let settingsLayoutQuestionTotals: [Interaction: Int] = [
        .settings(.showLibraryFolderRefused): 0,
        .settings(.clearStorageCache): 0,
        // The count includes the pop-up's menu panel, which lays out as it
        // opens and closes.
        .settings(.chooseStorageCacheLimit): 29,
        .settings(.toggleAskBeforeUnpinning): 2,
        // The form's row words and its closing note lay out with the rest of
        // the pane, which the read shows in place of its failure.
        .settings(.retryStorageRead): 121,
        .settings(.addSettingsFilenameValue): 97,
        .settings(.addSettingsFolderValue): 94,
        .saveFormat(.add): 1105,
        .saveFormat(.askToDelete): 45,
        .settings(.askToDisableSettingsCast): 0,
        .settings(.askToDisableSettingsDiscogs): 0,
        .settings(.cancelDisableSettingsDiscogs): 0,
        .settings(.changeSettingsAccent): 11,
        .settings(.changeSettingsCastFormat): 36,
        .settings(.changeSettingsDownloadLimit): 36,
        .settings(.changeSettingsLoudness): 0,
        .settings(.refuseSettingsLoudness): 0,
        .settings(.replaceSettingsLoudness): 0,
        // The Port row draws its draft field through MacPortField, a view
        // that counts its own layout questions.
        .settings(.changeSettingsMcpPort): 7,
        .saveFormat(.changeBitDepth): 236,
        .saveFormat(.changeBitrate): 236,
        .saveFormat(.changeCodec): 409,
        .saveFormat(.changeCodecStoringName): 61,
        .saveFormat(.changeCodecRefusingName): 179,
        .settings(.changeSettingsSideCountdown): 36,
        .settings(.changeSettingsSubsonicName): 0,
        .settings(.leaveSettingsSubsonicName): 0,
        .settings(.changeSettingsSubsonicNetwork): 43,
        // The pane lays out again when the status answer marks the password
        // saved.
        .settings(.changeSettingsSubsonicPassword): 8,
        .settings(.changeSettingsSubsonicPort): 0,
        .settings(.leaveSettingsSubsonicPort): 0,
        .settings(.pauseInSettingsSubsonicPort): 0,
        .settings(.changeSettingsTheme): 36,
        // The library's window asks 11 beside the pane's 36.
        .settings(.changeSettingsThemeBesideTheLibrary): 47,
        .settings(.changeSettingsTone): 29,
        .settings(.changeSettingsUploadLimit): 36,
        // The form lays out again as the check returns, after the saved
        // status arrived.
        .settings(.checkSettingsDiscogsKey): 99,
        // The two paragraphs under the box lay out again as it grows by the
        // spinner.
        .settings(.checkSettingsDiscogsKeyWhileReading): 29,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .saveFormat(.close): 112,
        // The receiver row lays out when playback stops. The form lays out
        // again when the preference update removes the two Cast sections.
        // 12 of them go to the line under the receiver's name, a view of its
        // own.
        .settings(.confirmDisableSettingsCast): 59,
        .settings(.confirmDisableSettingsDiscogs): 130,
        .settings(.copySettingsSubsonicAddress): 0,
        // The two rows take each other's places, and their switches and grips
        // lay out with them.
        .settings(.dragSettingsSource): 62,
        .settings(.pressSettingsSourceArrowKey): 62,
        .settings(.moveSettingsSourceByAction): 62,
        // The rows move twice: to their new places and back.
        .settings(.refuseSettingsSourceOrder): 124,
        .settings(.pressLastSettingsSource): 0,
        // The key's field leaves the box, which lays out again.
        .settings(.turnOffSettingsSource): 13,
        // The key's field comes into the box, which lays out again.
        .settings(.turnOnSettingsSource): 49,
        .settings(.openSettingsSourceLink): 0,
        // The key's spinner comes into the box and leaves with its field.
        .settings(.turnOffDiscogsWhileSavingKey): 19,
        .settings(.openSettingsServerFailureDetails): 8,
        .settings(.copySettingsMcpToken): 17,
        .settings(.openSettingsSubsonicNetworkMenu): 49,
        .settings(.leaveSettingsSubsonicEmptiedPassword): 0,
        .settings(.checkSettingsForUpdates): 0,
        .settings(.chooseSettingsPaneByArrowKey): 145,
        .settings(.clearSettingsFilename): 32,
        .settings(.deleteSettingsFilenameValue): 97,
        .settings(.forwardDeleteSettingsFilenameValue): 97,
        .settings(.undoSettingsFilename): 27,
        .saveFormat(.delete): 137,
        .settings(.disableSettingsCast): 2,
        // 12 of them go to the line under the receiver's name, a view of its
        // own.
        .settings(.disconnectSettingsReceiver): 86,
        .settings(.enableSettingsCast): 38,
        // The count includes what the Discogs notice adds: as one more view of
        // the pane's stack, it has the stack ask the logo and the button more.
        .settings(.openAboutSettings): 42,
        .settings(.openAppearanceSettings): 208,
        // The port field is a counted MacPortField, which SwiftUI asks 32
        // questions as it lays out the pane.
        .settings(.openAutomationSettings): 171,
        .settings(.openImportSettings): 317,
        // MacRadioRows counts each loudness choice's row beside the row's own
        // views.
        .settings(.openPlaybackSettings): 202,
        // The rows are the one format and its Add button, the file and folder
        // name fields, each with its preview, and the three extras.
        .settings(.openSaveAsSettings): 194,
        .saveFormat(.open): 978,
        .settings(.openSubsonicSettings): 132,
        .settings(.openTransfersSettings): 118,
        // 30 of them go to the line and the spinner of the receiver's row,
        // views of their own so that the connection's end draws nothing.
        .settings(.playOnSettingsReceiver): 102,
        .settings(.playOnReceiverWhileItsOwnerDecides): 110,
        .settings(.refuseAlbumDetail): 84,
        .settings(.refuseSettingsMcp): 52,
        .settings(.refuseSettingsTokenCopy): 0,
        .settings(.retryMcpStatusRead): 0,
        // The two paragraphs under the box lay out again as it grows by the
        // refusal's notice.
        .settings(.rejectSettingsDiscogsKey): 46,
        .saveFormat(.rename): 953,
        .saveFormat(.keepCodec): 39,
        .saveFormat(.keepBitrate): 29,
        .saveFormat(.leaveName): 0,
        .saveFormat(.failRename): 0,
        .saveFormat(.refuseName): 1277,
        // The form lays out again as the save returns, after the saved
        // status arrived.
        .settings(.saveSettingsDiscogsKey): 99,
        .settings(.showSettingsReceiverDetails): 106,
        .settings(.toggleSettingsCoverFile): 53,
        // The key's field leaves the box with the switch.
        .settings(.toggleSettingsDiscogs): 14,
        .settings(.toggleSettingsDownloads): 13,
        .settings(.toggleSettingsEmbedCover): 59,
        .settings(.toggleSettingsIdentify): 2,
        .settings(.toggleSettingsLoudnessTags): 53,
        .settings(.toggleSettingsMcp): 2,
        .settings(.toggleSettingsMcpWhileSaving): 2,
        .settings(.toggleSettingsMusicBrainz): 2,
        .settings(.toggleSettingsRestorePlayback): 2,
        .settings(.toggleSettingsSidePause): 2,
        .settings(.toggleSettingsSubsonic): 65,
        .settings(.toggleSettingsUploads): 13,
        .settings(.typeSettingsFilename): 132,
        .settings(.typeSettingsFolderName): 132,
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
