/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static let layoutQuestionTotals: [Interaction: Int] = [
        .releaseEditor(.openLibraryReleaseEditor): 4585,
        .releaseEditor(.removeLibraryReleaseArtist): 2091,
        // The artist field adds the “1 new” badge beside the updated credit line.
        .releaseEditor(.addLibraryReleaseArtist): 1485,
        .releaseEditor(.closeLibraryReleaseEditor): 2,
        .releaseEditor(.editReleaseAlbumTitle): 1,
        .releaseEditor(.cancelLibraryReleaseEdits): 2605,
        .releaseEditor(.saveLibraryReleaseEdit): 57,
        .releaseEditor(.askToDropReleaseTrackData): 1,
        .releaseEditor(.acceptDropReleaseTrackData): 578,
        .releaseEditor(.cancelDropReleaseTrackData): 0,
        .releaseEditor(.refuseToSaveClearedRelease): 1,
        .releaseEditor(.refuseStaleReleaseSave): 1342,
        .releaseEditor(.pickNewAlbumForRelease): 1308,
        // The picker measures the selected album's title and credit line.
        .releaseEditor(.pickExistingAlbumForRelease): 1308,
        .releaseEditor(.editReleaseAlbumYear): 1,
        .releaseEditor(.editReleasePressingYear): 1,
        .releaseEditor(.setReleaseStatus): 1189,
        .releaseEditor(.setReleaseCountry): 1189,
        .releaseEditor(.setReleasePackaging): 1189,
        .releaseEditor(.addReleaseDiscogsDetail): 1749,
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
        .releaseEditor(.unlinkReleaseRecords): 1243,
        .releaseEditor(.resetReleaseToFileMetadata): 1325,
        .releaseEditor(.refuseToResetReleaseFileTags): 1390,
        // The old form and the cleared form can lay out on separate frames.
        .releaseEditor(.clearReleaseMetadata): 4183,
        .releaseEditor(.editReleaseTrackTitle): 1,
        .releaseEditor(.addReleaseTrackArtist): 1352,
        .releaseEditor(.playTrackInReleaseEditor): 72,
        // Repeats count 1865 or 1866.
        .releaseEditor(.moveReleaseCueSheet): 1866,
        .releaseEditor(.rebindReleaseCueFile): 2404,
        .releaseEditor(.ignoreReleaseCueSheet): 2678,
        .releaseEditor(.refuseCueAudioFile): 0,
        .releaseEditor(.openEditorCoverPicker): 1451,
        .releaseEditor(.closeEditorCoverPicker): 2,
        .releaseEditor(.changeCoverInEditor): 3114,
        .releaseEditor(.openImageInEditor): 1638,
        .releaseEditor(.advanceEditorLightbox): 321,
        .releaseEditor(.zoomEditorLightbox): 0,
        .releaseEditor(.closeEditorLightbox): 162,
        .releaseEditor(.readEditorDocument): 108,
        .releaseEditor(.closeEditorDocument): 192,
        .startNewLibrary: 215,
        .typeCreatorName: 90,
        .cancelLibraryCreation: 314,
        .createWelcomeLibrary: 1433,
        .showAddLibraryMenu: 0,
        // The library window lays out the title bar and its search field together.
        .openWelcomeLibrary: 1254,
        .showWelcomeLibraryDetails: 233,
        .askToRemoveWelcomeLibrary: 1077,
        .cancelWelcomeRemoval: 0,
        // The row lays out its reported step before the refreshed list lays out.
        .removeWelcomeLibrary: 2059,
        .askToDeleteWelcomeLibrary: 1077,
        .deleteWelcomeLibrary: 1320,
        .askToRemoveUnopenableWelcomeLibrary: 0,
        .removeUnopenableWelcomeLibrary: 1831,
        .openWelcomeCodeEntry: 682,
        // The field lays out the edited text and the formatted code.
        .typeWelcomeCode: 146,
        // AppKit can lay out the outgoing sheet as the chooser reloads.
        .cancelWelcomeCodeEntry: 345,
        // AppKit places the title-bar controls as the library window opens.
        .retryLockedWelcomeLibrary: 1253,
        .retryBusyWelcomeLibrary: 1253,
        .showWelcomeOpenFailureDetails: 0,
        .resumeNowPlaying: 177,
        .pauseNowPlaying: 177,
        .nextTrack: 54,
        .previousTrack: 54,
        .restartTrack: 29,
        .seekNowPlaying: 21,
        .changePlaybackVolume: 8,
        .mutePlayback: 110,
        .unmutePlayback: 110,
        .repeatContext: 175,
        .repeatTrack: 175,
        .repeatOff: 175,
        .goToNowPlaying: 8,
        .openPlayOn: 81,
        // Repeats count from 385 to 425 as the pane's tabs measure in one turn or two.
        .openQueuePane: 425,
        // Closing the pane asked 80 questions in each of ten runs, 12
        // of them the albums view's.
        .closeQueuePane: 78,
        // Repeats count from 80 to 94.
        .closeSidePane: 94,
        .selectHistoryTab: 319,
        .selectPlaylistsTab: 308,
        .selectQueueTab: 215,
        .resumeFromQueueCard: 249,
        .pauseFromQueueCard: 249,
        .goToNowPlayingFromQueue: 8,
        .playQueuedEntry: 707,
        .playQueuedEntryByDoubleClick: 707,
        .removeQueuedEntry: 439,
        .removeHoveredQueueEntry: 490,
        .reorderQueuedEntry: 274,
        .clearUpNext: 267,
        .clearPlayingFrom: 147,
        .turnOnQueueShuffle: 415,
        .turnOffQueueShuffle: 261,
        .openSyncSettings: 1157,
        .showRestoreCode: 971,
        // In the Library alone, opening the detail asked 3657 questions in
        // each of seven runs on both Macs, 20 of them the albums view's.
        .openAlbumDetail: 3657,
        // Settings interaction totals.
        .addSettingsFilenameValue: 97,
        .addSettingsFolderValue: 94,
        .addSettingsSaveFormat: 1105,
        .askToDeleteSettingsSaveFormat: 0,
        .askToDisableSettingsCast: 0,
        .askToDisableSettingsDiscogs: 0,
        .changeAlbumDetail: 1821,
        .changeSettingsAccent: 226,
        .changeSettingsCastFormat: 48,
        .changeSettingsDownloadLimit: 48,
        .importSettings(.changeDestination): 53,
        .changeSettingsLoudness: 66,
        .changeSettingsMcpPort: 193,
        .changeSettingsSaveBitDepth: 236,
        .changeSettingsSaveBitrate: 236,
        .changeSettingsSaveCodec: 409,
        .changeSettingsSideCountdown: 48,
        .changeSettingsSubsonicName: 0,
        .leaveSettingsSubsonicName: 0,
        .changeSettingsSubsonicNetwork: 49,
        .changeSettingsSubsonicPassword: 140,
        .changeSettingsSubsonicPort: 0,
        .changeSettingsTheme: 529,
        .changeSettingsTone: 48,
        .changeSettingsUploadLimit: 48,
        .checkSettingsDiscogsKey: 513,
        .closeSettingsSaveFormat: 0,
        // The receiver row lays out when playback stops. The form lays out
        // again when the preference update removes the two Cast sections.
        .confirmDisableSettingsCast: 163,
        .confirmDisableSettingsDiscogs: 581,
        .copySettingsSubsonicAddress: 0,
        .deleteSettingsFilenameValue: 97,
        .forwardDeleteSettingsFilenameValue: 97,
        .deleteSettingsSaveFormat: 137,
        .importSettings(.disableAutomatic): 53,
        .disableSettingsCast: 83,
        .disconnectSettingsReceiver: 80,
        .enableSettingsCast: 159,
        .openAboutSettings: 80,
        .openAppearanceSettings: 299,
        .openAutomationSettings: 265,
        .openImportSettings: 634,
        .openPlaybackSettings: 244,
        .openSaveAsSettings: 285,
        .openSettingsSaveFormat: 978,
        .openSubsonicSettings: 216,
        .openTransfersSettings: 159,
        .playOnSettingsReceiver: 577,
        .refuseAlbumDetail: 1218,
        .refuseSettingsMcp: 205,
        .rejectSettingsDiscogsKey: 317,
        .renameSettingsSaveFormat: 953,
        .refuseSettingsSaveFormatName: 1277,
        .saveSettingsDiscogsKey: 513,
        .showSettingsReceiverDetails: 77,
        .importSettings(.enableAutomatic): 53,
        .toggleSettingsCoverFile: 53,
        .toggleSettingsDiscogs: 200,
        .toggleSettingsDownloads: 102,
        .toggleSettingsEmbedCover: 59,
        .toggleSettingsIdentify: 53,
        .toggleSettingsLoudnessTags: 53,
        .toggleSettingsMcp: 368,
        .toggleSettingsMusicBrainz: 133,
        .toggleSettingsRestorePlayback: 59,
        .toggleSettingsSidePause: 59,
        .toggleSettingsSubsonic: 279,
        .toggleSettingsUploads: 102,
        .typeSettingsFilename: 132,
        .typeSettingsFolderName: 132,
        // a ceiling: the highest of the runs, whose counts differ
        .searchCatalog: 2528,
        .closeAlbumDetailByButton: 80,
        .closeAlbumDetailByCard: 64,
        .switchAlbumDetailInRow: 338,
        .switchAlbumDetailToAnotherRow: 420,
        .showArtists: 462,
        .showComposers: 192,
        // The Library alone asked 254 questions in each of five runs.
        .showAlbums: 254,
        .showAlbumsAfterArtistScroll: 318,
        // Returning from Albums asked 1784 or 1788 questions in five runs.
        .returnToArtistsFromAlbums: 1609,
        .returnToArtistsFromComposers: 1379,
        .showComposersAfterArtistScroll: 966,
        .showEmptyComposers: 128,
        .showUnreadableComposers: 394,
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
        .reverseArtistSort: 94,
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
        .playAlbumFromCardMenu: 262,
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
        // Repeats count 92 or 104: in some, the field lays out once more as it takes the keyboard.
        .focusSearchByClick: 104,
        // SwiftUI repeats layout as the results card measures its content.
        .typeSearch: 414,
        // Typing asked 944 questions in nine of ten runs. The tenth, the
        // first of its process to draw the results card, asked 1116.
        .typeSearchWithNoMatches: 302,
        .openSearchAlbum: 1842,
        // SwiftUI repeats layout as the grid replaces Import.
        .openSearchAlbumFromImport: 912,
        .importList(.openMenu): 102,
        .importList(.chooseFoundFilter): 221,
        .importList(.open): 473,
        .importList(.showImported): 471,
        .importList(.showSkipped): 471,
        .importList(.showFound): 371,
        .importList(.changeOrder): 239,
        .importList(.search): 382,
        // A header click lays out the pressed button and the rows returned by the fold.
        .importList(.fold(.collapseGroup)): 200,
        .importList(.fold(.expandGroup)): 272,
        .importList(.fold(.collapseAllGroups)): 164,
        .importList(.fold(.expandAllGroups)): 236,
        .importList(.refreshFolder): 24,
        .importList(.removeFolder): 8,
        .importList(.selectAll): 116,
        .importList(.selectRow): 172,
        .importList(.selectNextRow): 69,
        .importList(.commandClickRow): 80,
        // Extending a range lays out the table's keyboard selection and the bulk pane.
        .importList(.shiftClickRow): 80,
        .importList(.shiftArrowRow): 80,
        .importList(.skipSelection): 1325,
        .importList(.separateRow): 239,
        .importList(.showAllFound): 495,
        .importList(.showNeedsYouFound): 362,
        .importList(.showIdentifiedFound): 208,
        .importList(.showUnmatchedFound): 208,
        .importList(.showNotLookedUpFound): 208,
        .openSearchTrack: 1882,
        .openSearchArtist: 869,
        .openSearchComposer: 881,
        .openSearchWork: 322,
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
        .browseImages: 336,
        // a ceiling: the highest of the runs, whose counts differ
        .openRenameLibrary: 1298,
        // a ceiling: the highest of the runs, whose counts differ
        .renameLibrary: 727,
        // a ceiling: the highest of the runs, whose counts differ
        .openCloudHomeSetup: 394,
        // a ceiling: the highest of the runs, whose counts differ
        .chooseAlbumRatingSystem: 105,
        // a ceiling: the highest of the runs, whose counts differ
        .chooseTrackRatingSystem: 105,
        // a ceiling: the highest of the runs, whose counts differ
        .cancelNewPlaylist: 456,
        .chooseRelease: 98,
        .clearPickedTracks: 0,
        .closeDetails: 116,
        // a ceiling: the highest of the runs, whose counts differ
        .exportRelease: 0,
        // a ceiling: the highest of the runs, whose counts differ
        .manageStorage: 318,
        // The sheet's fields lay out once as it opens: at most 480 questions
        // in three repeats in one launch.
        .newPlaylistWithTrack: 406,
        // a ceiling: the highest of the runs, whose counts differ
        .openArtistFromAlbum: 1923,
        // a ceiling: the highest of the runs, whose counts differ
        .openArtistFromDetails: 2747,
        .openDetails: 328,
        // The popover closes as the work page lays out and takes its reads.
        .openFromTrackCredits: 908,
        // a ceiling: the highest of the runs, whose counts differ
        .openWorkFromDetails: 1463,
        .pickTrack: 0,
        .pickTrackRange: 0,
        // a ceiling: the highest of the runs, whose counts differ
        .saveAlbumAs: 0,
        // a ceiling: the highest of the runs, whose counts differ
        .saveTrackAs: 0,
        .showTrackCredits: 158,
        // Repeats count from 484 to 496.
        .openHistory: 496,
        .showHistoryOfPerson: 166,
        .openAlbumFromHistoryByDoubleClick: 0,
        .openAlbumFromHistoryMenu: 0,
        .playFromHistoryMenu: 202,
        // The add badge's count shows on the queue button: the window lays
        // out its title bar once, and the button and its hover style each
        // answer one alignment question.
        // Repeats count from 18 to 20.
        .playNextFromHistoryMenu: 20,
        .addToQueueFromHistoryMenu: 18,
        .scrollMenuToHighlight: 21,
        // a ceiling: the highest of the runs, whose counts differ
        .pickArtistInList: 2121,
        .pickComposerInList: 685,
        .goBackToArtistList: 77,
        .openSeeAll: 5094,
        .goBackFromSeeAll: 1125,
        // In the Library alone, Back asked 273 or 289 questions in five runs.
        .goBackFromPersonPage: 289,
        // Opening the album asked 630 questions in each of three runs. The
        // albums view, now a child view whose layout counts on its own, asked
        // 36.
        .openAlbumFromPersonPage: 630,
        .editPerson: 485,
        .cancelPersonEdit: 52,
        .addOtherName: 226,
        .savePerson: 74,
        .browsePersonSources: 927,
        .openLinkCatalogSheet: 817,
        // a ceiling: the highest of the runs, whose counts differ
        .openMergeSheet: 681,
        .findMergePerson: 117,
        .pickMergePerson: 59,
        .previewMerge: 244,
        .mergePerson: 16,
        .openWorkFromComposerPage: 864,
        .openPartFromComposerPage: 864,
        .openPartFromWorkPage: 194,
        .openReleaseFromWorkPage: 752,
        // The double click asked at most 764 questions in seven runs, 36 of
        // them the albums view's.
        .openAlbumFromRecording: 752,
        .showRecordingCredits: 278,
        .backFromWorkPage: 791,
    ]
}
