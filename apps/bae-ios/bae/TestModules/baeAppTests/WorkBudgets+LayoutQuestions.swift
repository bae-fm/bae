/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static func layoutQuestions(in interaction: Interaction) -> Int {
        switch interaction {
        case .openAlbumDetail: 1004
        case .openHistory: 427
        case .openEmptyHistory: 251
        case .showAPersonsPlays: 132
        case .showAPersonWithNoPlays: 106
        case .openPlayedAlbum: 740
        case .openLibraries: 332
        case .leaveLibraries: 366
        case .openLibraryDetails: 449
        case .askToRemoveLibrary: 356
        case .removeLibrary: 480
        case .switchLibrary: 430
        case .removeOpenLibrary: 1804
        case .openTransferActivity: 410
        case .closeTransferActivity: 186
        case .openPinningFromActivity: 769
        case .pausePinningFromActivity: 100
        case .resumePinningFromActivity: 107
        case .openSyncFromActivity: 854
        case .showActivityProblem: 244
        case .dismissActivityProblem: 79
        case .pausePinQueue: 87
        case .resumePinQueue: 81
        case .retryPinQueue, .retryPin: 128
        case .showPinFailure: 31
        case .cancelPin: 86
        case .choosePinsAtOnce: 29
        case .leavePinning: 375
        case .openStorageReleases: 528
        case .filterStoragePinned, .filterStorageAll: 46
        case .filterStorageNotPinned: 49
        case .leaveStorageReleases: 188
        case .pinAlbumRelease: 174
        case .askToUnpinAlbumRelease: 246
        case .unpinAlbumRelease: 82
        case .closeAlbumByBackButton: 379
        case .closeAlbumBySwipe: 379
        case .openSearch: 315
        case .searchForAlbum: 141
        case .searchWithNoMatches: 107
        case .clearSearch: 376
        case .cancelSearch: 394
        case .openAlbumFromSearch: 497
        case .showAlbums: 355
        case .showArtists: 228
        case .showComposers: 228
        case .groupAlbumsByArtist: 130
        case .ungroupAlbums: 161
        case .sortAlbumsByTitle: 90
        case .sortAlbumsByArtist: 90
        case .sortAlbumsByYear: 90
        case .sortAlbumsByDateAdded: 90
        case .reverseAlbumSort: 90
        case .sortArtistsByName: 59
        case .sortArtistsByAlbumCount: 59
        case .reverseArtistSort: 59
        case .sortComposersByName: 59
        case .sortComposersByWorkCount: 59
        case .sortComposersByReleaseCount: 59
        case .reverseComposerSort: 59
        case .shuffleLibrary: 153
        case .openPersonMenu: 32
        case .searchAcrossSections: 163
        case .openArtistFromGroup: 440
        case .openArtistFromSearch: 373
        case .openTrackFromSearch: 470
        case .openWorkFromSearch: 248
        case .openComposerFromSearch: 367
        default: playerQuestions(in: interaction)
        }
    }

    private static func playerQuestions(in interaction: Interaction) -> Int {
        switch interaction {
        case .openFullPlayer: 108
        case .resumeFromMiniPlayer: 0
        case .nextFromMiniPlayer: 39
        case .pauseInFullPlayer: 26
        case .nextInFullPlayer: 69
        case .previousInFullPlayer: 69
        case .seekInFullPlayer: 12
        case .setVolume: 23
        case .setRepeat: 26
        case .closeFullPlayer: 147
        case .openTrackMenu: 37
        case .openPlayOn: 565
        case .openQueue: 938
        case .skipToQueueRow: 983
        case .removeFromQueue: 66
        case .moveQueueRow: 98
        default: settingsQuestions(in: interaction)
        }
    }

    private static func settingsQuestions(in interaction: Interaction) -> Int {
        switch interaction {
        case .openSettingsFromMore: 948
        case .openAbout: 412
        case .chooseTone: 642
        case .openLibraryPage: 786
        case .openRenameLibrary: 544
        case .chooseTrackRatings: 696
        case .turnOffPauseBetweenSides: 96
        case .turnOffRestoreOnLaunch: 96
        case .chooseLoudness: 55
        case .turnOnPlayOnOtherDevices: 149
        case .turnOnPinOverWiFi: 55
        case .choosePinsAtOnceInSettings: 1077
        case .chooseKeepUpTo: 569
        case .clearCache: 0
        case .openSyncPage: 980
        case .retrySyncNow: 0
        case .openS3KeySheetFromSignIn: 598
        case .openS3KeySheet: 612
        case .replaceS3Key: 721
        case .showRestoreCode: 79
        case .askResetFromCloud: 75
        case .confirmResetFromCloud: 68
        case .finishResetFromCloud: 0
        case .finishRemoval: 0
        case .leaveRemovalUnfinished: 0
        case .retryRemoval: 0
        case .retryFailedStep: 0
        case .showFailureDetails: 54
        case .openWorkPart: 155
        case .openWorkRelease: 449
        case .openNewPlaylistSheet: 204
        case .cancelNewPlaylist: 104
        case .openPlaylist: 520
        case .renamePlaylist: 725
        case .deletePlaylist: 263
        case .removePlaylistEntry: 130
        case .moveEntryByDrag: 182
        case .playPlaylist: 0
        case .shufflePlaylist: 86
        case .playFromEntry: 0
        case .addTrackToPlaylist: 122
        case .makePlaylist: 814
        default: preconditionFailure("no layout total for \(interaction)")
        }
    }
}
