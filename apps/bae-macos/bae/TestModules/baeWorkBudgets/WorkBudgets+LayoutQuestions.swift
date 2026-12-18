/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static let layoutQuestionTotals: [Interaction: Int] = [
        .releaseEditor(.openLibraryReleaseEditor): 6079,
        .releaseEditor(.removeLibraryReleaseArtist): 5329,
        // The artist field adds the “1 new” badge beside the updated credit line.
        .releaseEditor(.addLibraryReleaseArtist): 2214,
        .releaseEditor(.closeLibraryReleaseEditor): 2029,
        .releaseEditor(.editReleaseAlbumTitle): 1,
        .releaseEditor(.cancelLibraryReleaseEdits): 2605,
        .releaseEditor(.saveLibraryReleaseEdit): 3507,
        .releaseEditor(.askToDropReleaseTrackData): 1352,
        .releaseEditor(.acceptDropReleaseTrackData): 4797,
        .releaseEditor(.cancelDropReleaseTrackData): 729,
        .releaseEditor(.refuseToSaveClearedRelease): 1,
        .releaseEditor(.refuseStaleReleaseSave): 1342,
        .releaseEditor(.pickNewAlbumForRelease): 4181,
        // The picker measures the selected album's title and credit line.
        .releaseEditor(.pickExistingAlbumForRelease): 3807,
        .releaseEditor(.editReleaseAlbumYear): 2733,
        .releaseEditor(.editReleasePressingYear): 2687,
        .releaseEditor(.setReleaseStatus): 1189,
        .releaseEditor(.setReleaseCountry): 1189,
        .releaseEditor(.setReleasePackaging): 1189,
        .releaseEditor(.addReleaseDiscogsDetail): 2478,
        .releaseEditor(.removeReleaseDiscogsDetail): 1602,
        .releaseEditor(.editReleaseLabel): 1,
        .releaseEditor(.editReleaseBarcode): 1,
        .releaseEditor(.addReleaseLabel): 2249,
        .releaseEditor(.removeReleaseLabel): 1617,
        .releaseEditor(.addReleaseBarcode): 2184,
        .releaseEditor(.removeReleaseBarcode): 1735,
        .releaseEditor(.changeReleaseMediumCount): 2427,
        .releaseEditor(.removeReleaseMedium): 2697,
        .releaseEditor(.addReleaseMedium): 4211,
        .releaseEditor(.unlinkReleaseRecords): 4151,
        .releaseEditor(.resetReleaseToFileMetadata): 2054,
        .releaseEditor(.refuseToResetReleaseFileTags): 3887,
        // The old form and the cleared form can lay out on separate frames.
        .releaseEditor(.clearReleaseMetadata): 6415,
        .releaseEditor(.editReleaseTrackTitle): 2,
        .releaseEditor(.addReleaseTrackArtist): 3918,
        .releaseEditor(.playTrackInReleaseEditor): 429,
        .releaseEditor(.moveReleaseCueSheet): 6387,
        .releaseEditor(.rebindReleaseCueFile): 6226,
        .releaseEditor(.ignoreReleaseCueSheet): 2692,
        .releaseEditor(.refuseCueAudioFile): 0,
        .releaseEditor(.openEditorCoverPicker): 2240,
        .releaseEditor(.closeEditorCoverPicker): 790,
        .releaseEditor(.changeCoverInEditor): 4194,
        .releaseEditor(.openImageInEditor): 2377,
        .releaseEditor(.advanceEditorLightbox): 321,
        .releaseEditor(.zoomEditorLightbox): 0,
        .releaseEditor(.closeEditorLightbox): 891,
        .releaseEditor(.readEditorDocument): 731,
        .releaseEditor(.closeEditorDocument): 1409,
        .startNewLibrary: 260,
        .typeCreatorName: 104,
        .cancelLibraryCreation: 314,
        .createWelcomeLibrary: 1474,
        .showAddLibraryMenu: 0,
        // The library window lays out the title bar and its search field together.
        .openWelcomeLibrary: 1320,
        .showWelcomeLibraryDetails: 346,
        .askToRemoveWelcomeLibrary: 1077,
        .cancelWelcomeRemoval: 0,
        // The row lays out its reported step before the refreshed list lays out.
        .removeWelcomeLibrary: 2063,
        .askToDeleteWelcomeLibrary: 1077,
        .deleteWelcomeLibrary: 1320,
        .askToRemoveUnopenableWelcomeLibrary: 0,
        .removeUnopenableWelcomeLibrary: 1831,
        .openWelcomeCodeEntry: 682,
        // The field lays out the edited text and the formatted code.
        .typeWelcomeCode: 520,
        // AppKit can lay out the outgoing sheet as the chooser reloads.
        .cancelWelcomeCodeEntry: 345,
        // AppKit places the title-bar controls as the library window opens.
        .retryLockedWelcomeLibrary: 1311,
        .retryBusyWelcomeLibrary: 1284,
        .showWelcomeOpenFailureDetails: 0,
        .resumeNowPlaying: 205,
        .pauseNowPlaying: 205,
        .nextTrack: 102,
        .previousTrack: 80,
        .restartTrack: 57,
        .seekNowPlaying: 27,
        .changePlaybackVolume: 112,
        .mutePlayback: 112,
        .unmutePlayback: 112,
        .repeatContext: 203,
        .repeatTrack: 203,
        .repeatOff: 203,
        .goToNowPlaying: 8,
        .openPlayOn: 1240,
        .openQueuePane: 411,
        // Closing the pane asked 80 questions in each of ten runs, 12
        // of them the albums view's.
        .closeQueuePane: 80,
        .closeSidePane: 83,
        .selectHistoryTab: 440,
        .selectPlaylistsTab: 326,
        .selectQueueTab: 215,
        .resumeFromQueueCard: 277,
        .pauseFromQueueCard: 277,
        .goToNowPlayingFromQueue: 8,
        .playQueuedEntry: 879,
        .playQueuedEntryByDoubleClick: 733,
        .removeQueuedEntry: 439,
        .removeHoveredQueueEntry: 634,
        .reorderQueuedEntry: 274,
        .clearUpNext: 345,
        .clearPlayingFrom: 224,
        .turnOnQueueShuffle: 529,
        .turnOffQueueShuffle: 261,
        .openSyncSettings: 1210,
        .showRestoreCode: 971,
        // In the Library alone, opening the detail asked 3657 questions in
        // each of seven runs on both Macs, 20 of them the albums view's.
        .openAlbumDetail: 3657,
        // Settings interaction totals.
        .addSettingsFilenameValue: 97,
        .addSettingsFolderValue: 94,
        .addSettingsSaveFormat: 1188,
        .askToDeleteSettingsSaveFormat: 0,
        .askToDisableSettingsCast: 0,
        .askToDisableSettingsDiscogs: 0,
        .changeAlbumDetail: 1821,
        .changeSettingsAccent: 226,
        .changeSettingsCastFormat: 48,
        .changeSettingsDownloadLimit: 48,
        .importSettings(.changeDestination): 53,
        .changeSettingsLoudness: 242,
        .changeSettingsMcpPort: 193,
        .changeSettingsSaveBitDepth: 280,
        .changeSettingsSaveBitrate: 280,
        .changeSettingsSaveCodec: 409,
        .changeSettingsSideCountdown: 48,
        .changeSettingsSubsonicName: 0,
        .leaveSettingsSubsonicName: 0,
        .changeSettingsSubsonicNetwork: 49,
        .changeSettingsSubsonicPassword: 192,
        .changeSettingsSubsonicPort: 0,
        .changeSettingsTheme: 577,
        .changeSettingsTone: 48,
        .changeSettingsUploadLimit: 48,
        .checkSettingsDiscogsKey: 513,
        .closeSettingsSaveFormat: 49,
        // The receiver row lays out when playback stops. The form lays out
        // again when the preference update removes the two Cast sections.
        .confirmDisableSettingsCast: 225,
        .confirmDisableSettingsDiscogs: 581,
        .copySettingsSubsonicAddress: 0,
        .deleteSettingsFilenameValue: 97,
        .forwardDeleteSettingsFilenameValue: 97,
        .deleteSettingsSaveFormat: 137,
        .importSettings(.disableAutomatic): 53,
        .disableSettingsCast: 83,
        .disconnectSettingsReceiver: 80,
        .enableSettingsCast: 159,
        .openAboutSettings: 84,
        .openAppearanceSettings: 299,
        .openAutomationSettings: 265,
        .openImportSettings: 634,
        .openPlaybackSettings: 259,
        .openSaveAsSettings: 285,
        .openSettingsSaveFormat: 978,
        .openSubsonicSettings: 216,
        .openTransfersSettings: 159,
        .playOnSettingsReceiver: 577,
        .refuseAlbumDetail: 1218,
        .refuseSettingsMcp: 205,
        .rejectSettingsDiscogsKey: 317,
        .renameSettingsSaveFormat: 985,
        .refuseSettingsSaveFormatName: 1277,
        .saveSettingsDiscogsKey: 513,
        .showSettingsReceiverDetails: 170,
        .importSettings(.enableAutomatic): 53,
        .toggleSettingsCoverFile: 71,
        .toggleSettingsDiscogs: 237,
        .toggleSettingsDownloads: 102,
        .toggleSettingsEmbedCover: 91,
        .toggleSettingsIdentify: 57,
        .toggleSettingsLoudnessTags: 71,
        .toggleSettingsMcp: 368,
        .toggleSettingsMusicBrainz: 133,
        .toggleSettingsRestorePlayback: 59,
        .toggleSettingsSidePause: 59,
        .toggleSettingsSubsonic: 281,
        .toggleSettingsUploads: 102,
        .typeSettingsFilename: 132,
        .typeSettingsFolderName: 132,
        // a ceiling: the highest of the runs, whose counts differ
        .searchCatalog: 2528,
        .closeAlbumDetailByButton: 110,
        .closeAlbumDetailByCard: 102,
        .switchAlbumDetailInRow: 446,
        .switchAlbumDetailToAnotherRow: 526,
        .showArtists: 752,
        .showComposers: 192,
        // The Library alone asked 254 questions in each of five runs.
        .showAlbums: 254,
        .showAlbumsAfterArtistScroll: 471,
        // Returning from Albums asked 1784 or 1788 questions in five runs.
        .returnToArtistsFromAlbums: 1788,
        .returnToArtistsFromComposers: 1580,
        .showComposersAfterArtistScroll: 1167,
        .showEmptyComposers: 329,
        .showUnreadableComposers: 595,
        // The empty albums view asked 804 questions in each of five runs.
        .showEmptyAlbums: 804,
        // The unreadable albums view asked 1286 questions in each of five
        // runs.
        .showUnreadableAlbums: 1286,
        // The Library alone asked 80 questions in each of five runs.
        .reverseAlbumSort: 80,
        // The Library alone asked 284 questions in each of five runs.
        .addAlbumSortCriterion: 284,
        // The Library alone asked 281 or 297 questions in six runs.
        .changeAlbumSortField: 297,
        // The Library alone asked 240 questions in each of five runs.
        .removeAlbumSortCriterion: 240,
        .reverseArtistSort: 199,
        .changeArtistSortField: 306,
        .reverseComposerSort: 60,
        // The Library alone asked 110 or 126 questions in five runs.
        .groupAlbumsByArtist: 126,
        // The Library alone asked 96 or 112 questions in five runs.
        .ungroupAlbums: 112,
        // The scroll asked 28 questions in each of three runs. The albums
        // view, now a child view whose layout counts on its own, asked 4.
        .scrollAlbumGrid: 28,
        // The scroll asked 59 questions in each of five runs, 8 of them the
        // albums view's.
        .scrollGroupedAlbumGrid: 59,
        // The Library alone asked 2158 questions in each of five runs.
        .openArtistFromGridHeading: 2158,
        // The Library alone asked 2173 questions in each of five runs.
        .openArtistFromPinnedStrip: 2173,
        // In the Library alone, a pick changes only the tints of AppKit's
        // cards, which asks SwiftUI no layout question.
        .pickAlbumCard: 0,
        .unpickAlbumCard: 0,
        .pickAlbumCardRange: 0,
        .playAlbumFromCardMenu: 282,
        // The add badge's overlay asks the queue button for its alignment
        // guides as the window lays out once: 32 questions in each of twelve
        // repeats in one launch.
        .addAlbumToQueueFromCardMenu: 32,
        .addAlbumNextFromCardMenu: 32,
        // AppKit can lay out the controls again as the sheet takes focus.
        // In the Library alone, Delete album on the menu asked 32 questions in
        // each of five runs.
        .askToDeleteAlbumFromCardMenu: 32,
        // In the Library alone, deleting asked 80 questions in each of five
        // runs.
        .deleteAlbum: 80,
        .focusSearchFromViewMenu: 106,
        .focusSearchByClick: 92,
        // SwiftUI repeats layout as the results card measures its content.
        .typeSearch: 1261,
        // Typing asked 944 questions in nine of ten runs. The tenth, the
        // first of its process to draw the results card, asked 1116.
        .typeSearchWithNoMatches: 944,
        .openSearchAlbum: 2566,
        // SwiftUI repeats layout as the grid replaces Import.
        .openSearchAlbumFromImport: 1604,
        .importList(.openMenu): 160,
        .importList(.chooseFoundFilter): 317,
        .importList(.open): 1146,
        .importList(.showImported): 575,
        .importList(.showSkipped): 571,
        .importList(.showFound): 481,
        .importList(.changeOrder): 349,
        .importList(.search): 536,
        // A header click lays out the pressed button and the rows returned by the fold.
        .importList(.fold(.collapseGroup)): 320,
        .importList(.fold(.expandGroup)): 392,
        .importList(.fold(.collapseAllGroups)): 275,
        .importList(.fold(.expandAllGroups)): 322,
        .importList(.refreshFolder): 96,
        .importList(.removeFolder): 32,
        .importList(.selectAll): 275,
        .importList(.selectRow): 1255,
        .importList(.selectNextRow): 157,
        .importList(.commandClickRow): 158,
        // Extending a range lays out the table's keyboard selection and the bulk pane.
        .importList(.shiftClickRow): 158,
        .importList(.shiftArrowRow): 172,
        .importList(.skipSelection): 1881,
        .importList(.separateRow): 400,
        .importList(.showAllFound): 619,
        .importList(.showNeedsYouFound): 458,
        .importList(.showIdentifiedFound): 304,
        .importList(.showUnmatchedFound): 304,
        .importList(.showNotLookedUpFound): 304,
        .openSearchTrack: 2552,
        .openSearchArtist: 1845,
        .openSearchComposer: 1719,
        .openSearchWork: 1040,
        // a ceiling: the highest of the runs, whose counts differ
        .addAlbumToQueue: 3236,
        // a ceiling: the highest of the runs, whose counts differ
        .addPickedToPlaylist: 2390,
        // a ceiling: the highest of the runs, whose counts differ
        .addPickedToQueue: 2968,
        .addTrackToPlaylist: 2519,
        // a ceiling: the highest of the runs, whose counts differ
        .addTrackToQueue: 2870,
        .clearAlbumRating: 2444,
        .clearTrackRating: 2313,
        // a ceiling: the highest of the runs, whose counts differ
        .deleteAlbumFromPage: 6291,
        .deleteRelease: 5786,
        .heartAlbum: 2757,
        .heartTrack: 2610,
        // a ceiling: the highest of the runs, whose counts differ
        .playAlbum: 911,
        // a ceiling: the highest of the runs, whose counts differ
        .playAlbumNext: 3272,
        // a ceiling: the highest of the runs, whose counts differ
        .playFromTrack: 836,
        // a ceiling: the highest of the runs, whose counts differ
        .playPickedNext: 2968,
        // a ceiling: the highest of the runs, whose counts differ
        .playPickedTracks: 3832,
        // a ceiling: the highest of the runs, whose counts differ
        .playTrackFromMenu: 3130,
        .playTrackNext: 2886,
        // a ceiling: the highest of the runs, whose counts differ
        .rateAlbum: 2482,
        // a ceiling: the highest of the runs, whose counts differ
        .rateTrack: 2460,
        // a ceiling: the highest of the runs, whose counts differ
        .setPrimaryRelease: 2682,
        // a ceiling: the highest of the runs, whose counts differ
        .shuffleAlbum: 3300,
        // a ceiling: the highest of the runs, whose counts differ
        .unheartAlbum: 2699,
        // a ceiling: the highest of the runs, whose counts differ
        .unheartTrack: 2470,
        .browseImages: 1282,
        // a ceiling: the highest of the runs, whose counts differ
        .openRenameLibrary: 4508,
        // a ceiling: the highest of the runs, whose counts differ
        .renameLibrary: 3354,
        // a ceiling: the highest of the runs, whose counts differ
        .openCloudHomeSetup: 938,
        // a ceiling: the highest of the runs, whose counts differ
        .chooseAlbumRatingSystem: 137,
        // a ceiling: the highest of the runs, whose counts differ
        .chooseTrackRatingSystem: 137,
        // a ceiling: the highest of the runs, whose counts differ
        .cancelNewPlaylist: 2312,
        .chooseRelease: 376,
        .clearPickedTracks: 40,
        .closeDetails: 2336,
        // a ceiling: the highest of the runs, whose counts differ
        .exportRelease: 2360,
        // a ceiling: the highest of the runs, whose counts differ
        .manageStorage: 5010,
        // The sheet's fields lay out once as it opens: at most 480 questions
        // in three repeats in one launch.
        .newPlaylistWithTrack: 480,
        // a ceiling: the highest of the runs, whose counts differ
        .openArtistFromAlbum: 2502,
        // a ceiling: the highest of the runs, whose counts differ
        .openArtistFromDetails: 5129,
        .openDetails: 2729,
        // The popover closes as the work page lays out and takes its reads.
        .openFromTrackCredits: 2212,
        // a ceiling: the highest of the runs, whose counts differ
        .openWorkFromDetails: 3253,
        .pickTrack: 80,
        .pickTrackRange: 40,
        // a ceiling: the highest of the runs, whose counts differ
        .saveAlbumAs: 2400,
        // a ceiling: the highest of the runs, whose counts differ
        .saveTrackAs: 2400,
        .showTrackCredits: 2808,
        .openHistory: 484,
        .showHistoryOfPerson: 166,
        .openAlbumFromHistoryByDoubleClick: 0,
        .openAlbumFromHistoryMenu: 0,
        .playFromHistoryMenu: 218,
        // The add badge's count shows on the queue button: the window lays
        // out its title bar once, and the button and its hover style each
        // answer one alignment question.
        .playNextFromHistoryMenu: 18,
        .addToQueueFromHistoryMenu: 18,
        .scrollMenuToHighlight: 21,
        // a ceiling: the highest of the runs, whose counts differ
        .pickArtistInList: 3006,
        .pickComposerInList: 1011,
        .goBackToArtistList: 77,
        .openSeeAll: 5106,
        .goBackFromSeeAll: 1125,
        // In the Library alone, Back asked 273 or 289 questions in five runs.
        .goBackFromPersonPage: 289,
        // Opening the album asked 630 questions in each of three runs. The
        // albums view, now a child view whose layout counts on its own, asked
        // 36.
        .openAlbumFromPersonPage: 630,
        .editPerson: 2578,
        .cancelPersonEdit: 1417,
        .addOtherName: 226,
        .savePerson: 74,
        .browsePersonSources: 927,
        .openLinkCatalogSheet: 1632,
        // a ceiling: the highest of the runs, whose counts differ
        .openMergeSheet: 2810,
        .findMergePerson: 117,
        .pickMergePerson: 59,
        .previewMerge: 244,
        .mergePerson: 1491,
        .openWorkFromComposerPage: 876,
        .openPartFromComposerPage: 1132,
        .openPartFromWorkPage: 423,
        .openReleaseFromWorkPage: 822,
        // The double click asked at most 764 questions in seven runs, 36 of
        // them the albums view's.
        .openAlbumFromRecording: 764,
        .showRecordingCredits: 902,
        .backFromWorkPage: 822,
    ]
}
