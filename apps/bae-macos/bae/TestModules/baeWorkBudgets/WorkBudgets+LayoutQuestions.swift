/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture. An
/// interaction that opens one of bae's menus counts its panel's questions
/// too: the panel's content answers once as the menu measures it and once
/// at the panel's size.
extension WorkBudgets {
    static let layoutQuestionTotals: [Interaction: Int] = [
        .releaseEditor(.openLibraryReleaseEditor): 4585,
        .releaseEditor(.removeLibraryReleaseArtist): 2091,
        // The artist field adds the “1 new” badge beside the updated credit line.
        .releaseEditor(.addLibraryReleaseArtist): 1485,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .releaseEditor(.closeLibraryReleaseEditor): 571,
        .releaseEditor(.editReleaseAlbumTitle): 1,
        // Over the fake core, whose search answers in the order the test
        // gives; the release groups' views answer most.
        .releaseEditor(.searchCatalog): 2825,
        .releaseEditor(.identifyReleaseAutomatically): 831,
        .releaseEditor(.leaveReleaseSearch): 3549,
        .releaseEditor(.pickReleasePressing): 6265,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.cancelLibraryReleaseEdits): 2606,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .releaseEditor(.saveLibraryReleaseEdit): 632,
        .releaseEditor(.askToDropReleaseTrackData): 1,
        .releaseEditor(.acceptDropReleaseTrackData): 578,
        .releaseEditor(.cancelDropReleaseTrackData): 0,
        .releaseEditor(.refuseToSaveClearedRelease): 1,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.refuseStaleReleaseSave): 1343,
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
        // CI's runs of the whole class count 1244; named runs count 1243.
        .releaseEditor(.unlinkReleaseRecords): 1244,
        // CI's runs of the whole class count 1326; named runs count 1325.
        .releaseEditor(.resetReleaseToFileMetadata): 1326,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.refuseToResetReleaseFileTags): 1391,
        // The old form and the cleared form can lay out on separate frames.
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.clearReleaseMetadata): 4184,
        .releaseEditor(.editReleaseTrackTitle): 1,
        // The count includes an alignment question that the length column of
        // each of the three track rows answers.
        .releaseEditor(.addReleaseTrackArtist): 1355,
        .releaseEditor(.playTrackInReleaseEditor): 72,
        // Three repeats of the case give this count each time. It counts the
        // Side or disc menu's panel with the window.
        .releaseEditor(.moveReleaseCueSheet): 1905,
        // Three repeats of the case give this count each time. It counts the
        // Audio file menu's panel with the window, and the editor's fields
        // and buttons ask the most: CommittedTextField and MacInlineField 384
        // each, MacButton 256.
        .releaseEditor(.rebindReleaseCueFile): 2420,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.ignoreReleaseCueSheet): 2679,
        .releaseEditor(.refuseCueAudioFile): 0,
        // The opening sheet's views are laid out once more; repeats differ by 11.
        .releaseEditor(.openEditorCoverPicker): 1678,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .releaseEditor(.closeEditorCoverPicker): 61,
        // Use as cover closes the picker, whose sheet's views are laid out once
        // more as it detaches, as when Done closes it.
        .releaseEditor(.changeCoverInEditor): 3173,
        // The opening sheet's views are laid out once more; repeats differ by 11.
        .releaseEditor(.openImageInEditor): 1865,
        .releaseEditor(.advanceEditorLightbox): 321,
        .releaseEditor(.zoomEditorLightbox): 0,
        .releaseEditor(.closeEditorLightbox): 162,
        // CI's runs of the whole class count 113; named runs count 108.
        .releaseEditor(.readEditorDocument): 113,
        .releaseEditor(.closeEditorDocument): 192,
        .syncPage(.openSyncPage): 276,
        .syncPage(.showRestoreCode): 76,
        .syncPage(.retrySyncNow): 0,
        // Run alone, the sheet asks 405; run after the People cases, 390.
        .syncPage(.openS3KeySheet): 405,
        .syncPage(.leaveSyncPage): 34,
        .peoplePage(.openPeopleAndDevices): 231,
        // The case runs in a launch of its own (PersonRenameSheetTests).
        .peoplePage(.openRenameProfile): 323,
        // Run with the Sync cases, the sheet asks 1934; run alone, 1768.
        .peoplePage(.openInviteSheet): 1934,
        .peoplePage(.openPerson): 279,
        .peoplePage(.openDevices): 200,
        .peoplePage(.openAddDevice): 369,
        .peoplePage(.saveProfileName): 218,
        .peoplePage(.changeHistorySharing): 92,
        .peoplePage(.askToRemoveDevice): 45,
        .peoplePage(.removeDevice): 62,
        .peoplePage(.changeRole): 51,
        .peoplePage(.askToRemovePerson): 0,
        .peoplePage(.removePerson): 337,
        // Two of three runs gave 360 and one gave 317, as the section closed in the
        // same turn as the change left the list.
        .peoplePage(.dismissAdminChange): 360,
        .storageAction(.pinRelease): 371,
        .storageAction(.cancelPinning): 147,
        .storageAction(.askToUnpinRelease): 32,
        .storageAction(.askToMoveReleaseToCloud): 32,
        // Three runs gave 182 and one gave 199.
        .storageAction(.confirmUnpinRelease): 199,
        .storageAction(.confirmMoveReleaseToCloud): 212,
        .storageAction(.retryFailedPin): 417,
        .storageAction(.askWhereToMoveToThisMac): 0,
        // The release list and its table are counted views of their own, so
        // that a new list runs neither the window nor its toolbar, and their
        // layouts add up to 36 questions to each Storage Manager case.
        .storageManager(.selectRelease): 164,
        .storageManager(.commandClickRelease): 86,
        .storageManager(.askToMoveToCloud): 98,
        .storageManager(.confirmMoveToCloud): 98,
        .storageManager(.pinRelease): 1,
        .storageManager(.askToUnpin): 98,
        .storageManager(.confirmUnpin): 98,
        // Named runs count 611 for the one row left on screen, and CI's runs
        // of the whole target count 660: there the list's table and the
        // hairlines each count 11 more, and the rows' cells count the same.
        .storageManager(.filterByText): 660,
        // Three repeats give 998 each time for the two rows left on screen.
        .storageManager(.showCloudReleases): 998,
        // Three repeats give 1894 each time for the four rows on screen.
        .storageManager(.sortBySize): 1894,
        // Three repeats of the case give 478, 478 and 482.
        .welcomeCode(.acknowledgeEndedInvite): 482,
        // Three repeats of the case give this count each time.
        .welcomeCode(.cancelRestore): 427,
        .cloudHomeSetup(.chooseProvider): 66,
        .cloudHomeSetup(.continueToProvider): 770,
        .cloudHomeSetup(.leaveProviderScreen): 414,
        .cloudHomeSetup(.closeProviderList): 0,
        // Three repeats of the case give this count each time.
        .cloudHomeSetup(.setUpS3): 667,
        .cloudHomeSetup(.finishSetup): 92,
        // The case runs in a launch of its own (WelcomeNameStepTests).
        .startNewLibrary: 215,
        .typeCreatorName: 90,
        .clearStorageCache: 0,
        // The count includes the pop-up's menu panel, which lays out as it
        // opens and closes.
        .chooseStorageCacheLimit: 101,
        .toggleAskBeforeUnpinning: 58,
        .askToDeleteBeforeReset: 0,
        .cancelDeleteBeforeReset: 0,
        .confirmDeleteBeforeReset: 94,
        .retryStorageRead: 215,
        .restoreFromCode: 258,
        .readRestoreCodeWithoutKey: 397,
        .addS3Key: 309,
        .readInvite: 252,
        .joinLibrary: 306,
        .readPairingCode: 377,
        .openSavedCodeRestore: 57,
        .restoreSavedCode: 205,
        .askToDeleteSavedCode: 0,
        .confirmDeleteSavedCode: 260,
        .cancelLibraryCreation: 314,
        .createWelcomeLibrary: 1433,
        .showAddLibraryMenu: 48,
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
        // The row lays out both reported steps before the refreshed list lays
        // out.
        .removeUnopenableWelcomeLibrary: 2243,
        .openWelcomeCodeEntry: 682,
        // The field lays out the edited text and the formatted code.
        .typeWelcomeCode: 146,
        // AppKit can lay out the outgoing sheet as the chooser reloads.
        .cancelWelcomeCodeEntry: 345,
        // AppKit places the title-bar controls as the library window opens.
        .retryLockedWelcomeLibrary: 1253,
        .retryBusyWelcomeLibrary: 1253,
        .showWelcomeOpenFailureDetails: 12,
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
        .openQueuePane: 352,
        .closeQueuePane: 78,
        .closeSidePane: 68,
        .selectHistoryTab: 319,
        .selectPlaylistsTab: 308,
        .openPlaylist: 830,
        // 607: each PlaylistListEntry view counts its own layout questions.
        .backToPlaylists: 607,
        .openNewPlaylist: 636,
        .createPlaylist: 1065,
        .playPlaylist: 14,
        // 43 of them go to the options menu that offers Shuffle.
        .shufflePlaylist: 62,
        // Repeats count 412 or 413.
        .savePlaylist: 413,
        // AppKit slides the question's sheet out on real time and lays the
        // window out on each frame of the slide, so the count varies with
        // the Mac's load: repeats of the same cases count 1151, 1172 or 1215.
        .deletePlaylist: 1215,
        .playPlaylistEntry: 0,
        // 40 of them go to the row menu that offers Remove from playlist.
        .removePlaylistEntry: 247,
        // Repeats count 247 or 279.
        .showImportSection: 279,
        .showLibrarySection: 443,
        // 40 of them go to the person's menu, and the rest lay out the
        // Playlists pane as it opens beside the albums. Named runs count 495;
        // after the Edit menu's clipboard cases in the same launch, as in
        // CI's runs of the whole target, some launches count 496.
        .openPlaylistsFromPersonMenu: 496,
        .openActivityPanel: 366,
        // Named runs count 182; launches that count one more for opening
        // Playlists count one more here too.
        .toggleQueueFromViewMenu: 183,
        .fullWidthFromViewMenu: 66,
        // Repeats count 422 or 436.
        .artistsFromViewMenu: 436,
        .shuffleLibraryFromMenu: 14,
        // Six runs count 501 each: MacTrackRow and PlaylistEntryRow 84 each,
        // MacPlaylistPage and PlaylistsContent 48 each, MacQueuePanel 32, the
        // rest in the window's containers.
        .movePlaylistEntry: 501,
        .selectQueueTab: 215,
        .resumeFromQueueCard: 249,
        .pauseFromQueueCard: 249,
        .goToNowPlayingFromQueue: 8,
        .playQueuedEntry: 726,
        .playQueuedEntryByDoubleClick: 707,
        .removeQueuedEntry: 504,
        .removeHoveredQueueEntry: 490,
        .reorderQueuedEntry: 274,
        .clearUpNext: 267,
        .clearPlayingFrom: 147,
        .turnOnQueueShuffle: 415,
        .turnOffQueueShuffle: 261,
        // In the Library alone, 20 of the questions are the albums view's.
        .openAlbumDetail: 773,
        // Settings interaction totals.
        .addSettingsFilenameValue: 97,
        .addSettingsFolderValue: 94,
        .addSettingsSaveFormat: 1105,
        .askToDeleteSettingsSaveFormat: 45,
        .askToDisableSettingsCast: 0,
        .askToDisableSettingsDiscogs: 0,
        .changeAlbumDetail: 1821,
        .changeSettingsAccent: 226,
        .changeSettingsCastFormat: 96,
        .changeSettingsDownloadLimit: 96,
        .importSettings(.changeDestination): 90,
        .changeSettingsLoudness: 66,
        // The Port row draws its draft field through MacPortField, a view
        // that counts its own layout questions.
        .changeSettingsMcpPort: 224,
        .changeSettingsSaveBitDepth: 236,
        .changeSettingsSaveBitrate: 236,
        .changeSettingsSaveCodec: 409,
        .changeSettingsSideCountdown: 96,
        .changeSettingsSubsonicName: 0,
        .leaveSettingsSubsonicName: 0,
        .changeSettingsSubsonicNetwork: 107,
        // The pane lays out again when the status answer marks the password
        // saved.
        .changeSettingsSubsonicPassword: 192,
        .changeSettingsSubsonicPort: 0,
        .changeSettingsTheme: 577,
        .changeSettingsTone: 96,
        .changeSettingsUploadLimit: 96,
        .checkSettingsDiscogsKey: 513,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .closeSettingsSaveFormat: 112,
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
        .disconnectSettingsReceiver: 125,
        .enableSettingsCast: 159,
        .openAboutSettings: 80,
        .openAppearanceSettings: 299,
        // The port field is a counted MacPortField, which SwiftUI asks 32
        // questions as it lays out the pane.
        .openAutomationSettings: 297,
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
        .showSettingsReceiverDetails: 122,
        .importSettings(.enableAutomatic): 53,
        .toggleSettingsCoverFile: 53,
        .toggleSettingsDiscogs: 200,
        .toggleSettingsDownloads: 102,
        .toggleSettingsEmbedCover: 59,
        .toggleSettingsIdentify: 53,
        .toggleSettingsLoudnessTags: 53,
        .toggleSettingsMcp: 360,
        .toggleSettingsMusicBrainz: 133,
        .toggleSettingsRestorePlayback: 59,
        .toggleSettingsSidePause: 59,
        .toggleSettingsSubsonic: 279,
        .toggleSettingsUploads: 102,
        .typeSettingsFilename: 132,
        .typeSettingsFolderName: 132,
        // Fresh launches count from 1621 to 2305.
        .closeAlbumDetailByButton: 80,
        .closeAlbumDetailByCard: 64,
        .switchAlbumDetailInRow: 301,
        .switchAlbumDetailToAnotherRow: 409,
        .showArtists: 503,
        .showComposers: 233,
        .showAlbums: 283,
        // Repeats count 322 or 340: in the higher runs the albums build one
        // more More menu button (MacMoreMenu, MacMenuOpener, MacButton).
        .showAlbumsAfterArtistScroll: 340,
        .returnToArtistsFromAlbums: 1646,
        .returnToArtistsFromComposers: 1416,
        .showComposersAfterArtistScroll: 1007,
        .showEmptyComposers: 173,
        .showUnreadableComposers: 439,
        // The empty library draws the shared placeholder, whose stacks ask
        // more layout questions than the one column it replaced.
        .showEmptyAlbums: 926,
        .showUnreadableAlbums: 1331,
        .reverseAlbumSort: 64,
        .addAlbumSortCriterion: 313,
        .changeAlbumSortField: 294,
        .removeAlbumSortCriterion: 208,
        .reverseArtistSort: 94,
        .changeArtistSortField: 351,
        .reverseComposerSort: 60,
        .groupAlbumsByArtist: 94,
        .ungroupAlbums: 80,
        // The albums view, a child view whose layout counts on its own, asks 4.
        .scrollAlbumGrid: 28,
        // 8 of the questions are the albums view's.
        .scrollGroupedAlbumGrid: 59,
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings.
        .openArtistFromGridHeading: 1399,
        // As for a grid heading.
        .openArtistFromPinnedStrip: 1399,
        // In the Library alone, a pick changes only the tints of AppKit's
        // cards, which asks SwiftUI no layout question.
        .pickAlbumCard: 0,
        .unpickAlbumCard: 0,
        .pickAlbumCardRange: 0,
        .playAlbumFromCardMenu: 239,
        // The add badge's overlay asks the queue button for its alignment
        // guides as the window lays out once.
        .addAlbumToQueueFromCardMenu: 32,
        .addAlbumNextFromCardMenu: 32,
        // AppKit can lay out the controls again as the sheet takes focus.
        .askToDeleteAlbumFromCardMenu: 32,
        .deleteAlbum: 80,
        .focusSearchFromViewMenu: 106,
        // Repeats count 92 or 104: in some, the field lays out once more as it takes the keyboard.
        .focusSearchByClick: 104,
        // SwiftUI repeats layout as the results card measures its content.
        .typeSearch: 414,
        .typeSearchWithNoMatches: 302,
        .openSearchAlbum: 1842,
        // SwiftUI repeats layout as the grid replaces Import.
        .openSearchAlbumFromImport: 917,
        .importList(.openMenu): 88,
        .importList(.chooseFoundFilter): 191,
        // CI's runs of the whole class count up to 7 more than named runs.
        .importList(.open): 426,
        .importList(.showImported): 397,
        .importList(.showSkipped): 397,
        // The case counts in the inactive app, whose window can lay out once
        // more. Repeats count 369 or 389.
        .importList(.showFound): 389,
        .importList(.changeOrder): 217,
        // Repeats count 308 or 316.
        .importList(.search): 316,
        // A header click lays out the pressed button and the rows returned by the fold.
        .importList(.fold(.collapseGroup)): 176,
        .importList(.fold(.expandGroup)): 248,
        .importList(.fold(.collapseAllGroups)): 152,
        .importList(.fold(.expandAllGroups)): 214,
        .importList(.refreshFolder): 24,
        .importList(.removeFolder): 8,
        .importList(.selectAll): 116,
        // Repeats count 172 or 180.
        .importList(.selectRow): 180,
        .importList(.selectNextRow): 69,
        .importList(.commandClickRow): 80,
        // Extending a range lays out the table's keyboard selection and the bulk pane.
        .importList(.shiftClickRow): 80,
        .importList(.shiftArrowRow): 80,
        // Repeats count 1332 or 1340: in some runs the window lays out its
        // root once more in the same turns (MacImportWindow and
        // MainWindowChrome asked 14 times instead of 13, 4 questions each).
        .importList(.skipSelection): 1340,
        // Runs of each gave 1312 or 1320.
        .importList(.identifySelection): 1320,
        .importList(.importSelection): 1320,
        .importList(.separateRow): 207,
        .importPane(.identifyAutomatically): 300,
        .importPane(.searchCatalog): 1288,
        // In two of three runs SwiftUI lays out the window's root once more, 8
        // questions.
        .importPane(.pickPressing): 1241,
        .importPane(.editAlbumTitle): 25,
        // As the picker closes, the window becomes key again and the sheet
        // ends; in some runs SwiftUI lays the closing sheet out once more
        // as it updates the window for the two, 59 questions.
        .importPane(.changeCover): 667,
        .importPane(.startImport): 100,
        .importList(.showAllFound): 457,
        .importList(.showNeedsYouFound): 332,
        .importList(.showIdentifiedFound): 178,
        .importList(.showUnmatchedFound): 178,
        .importList(.showNotLookedUpFound): 178,
        // The picked album's track columns build the rows the scroll to the
        // picked track's row shows, 60 of them, and each row lays out in a
        // hosting view of its own (MacTrackColumns.swift). Three repeats give
        // 1952 each. The most questions go to the track rows: MacTrackLead
        // 426, Stars 307, ShadowedFace 248, MacTrackRow 247.
        .openSearchTrack: 1952,
        // The artist's page lays the window out again as each read and cover
        // answers. 4 of the questions place the strip that covers the gap
        // above the page's section headings.
        .openSearchArtist: 893,
        // As for an artist.
        .openSearchComposer: 905,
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
        // the release picker marks the playing release with a speaker, and
        // the now playing bar shows the album's cover; a ceiling, as the main
        // window's outer views ask 26 more in some runs than in others, over
        // the same number of layout turns
        .playAlbum: 1127,
        // a ceiling: the highest of the runs, whose counts differ
        .playAlbumNext: 3272,
        // the release picker marks the playing release with a speaker; a
        // ceiling, as some runs split the play's steps over two turns more
        .playFromTrack: 1035,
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
        // Repeats count from 1298 to 1339.
        .openRenameLibrary: 1339,
        // Repeats count from 665 to 727.
        .renameLibrary: 727,
        .openCloudHomeSetup: 394,
        .chooseAlbumRatingSystem: 153,
        .chooseTrackRatingSystem: 153,
        // Repeats count from 404 to 456.
        .cancelNewPlaylist: 456,
        // the picked release lists four tracks
        .chooseRelease: 170,
        .clearPickedTracks: 0,
        .closeDetails: 116,
        .exportRelease: 78,
        // The case counts in the active app, inside a key focus scope.
        // Repeats give the same count.
        .manageStorage: 409,
        // The sheet's fields lay out once as it opens.
        .newPlaylistWithTrack: 466,
        // The highest count of repeated runs.
        .openArtistFromAlbum: 1598,
        // Four runs count from 2052 to 2228, as some runs split the steps
        // over more turns.
        .openArtistFromDetails: 2228,
        .openDetails: 328,
        // The popover closes, and the work's page lays out once for its
        // head, once for its other reads and once for the Back button's
        // title, which the fake core answers in frames of their own. The
        // grid's open album detail under the page, whose track column is an
        // AppKit view, lays out its head, artists and panel once in the
        // count (21 questions). Repeats give the same count.
        .openFromTrackCredits: 776,
        // As for Credits, with the sheet in place of the popover.
        .openWorkFromDetails: 973,
        .pickTrack: 0,
        .pickTrackRange: 0,
        .saveAlbumAs: 78,
        .saveTrackAs: 55,
        // a ceiling: some runs draw the popover's credits a second time
        .showTrackCredits: 213,
        // Repeats count up to 520; the window's own part varies by 12.
        .openHistory: 520,
        .showHistoryOfPerson: 211,
        .openAlbumFromHistoryByDoubleClick: 0,
        .openAlbumFromHistoryMenu: 65,
        .playFromHistoryMenu: 256,
        // The add badge's count shows on the queue button: the window lays
        // out its title bar once, and the button and its hover style each
        // answer one alignment question, and the menu's panel asks 65 more.
        // Repeats count 85, and CI's runs on main counted the window's part
        // up to 2 more.
        .playNextFromHistoryMenu: 87,
        // As for Play next: repeats count 85, and CI's runs on main counted
        // the window's part up to 2 more.
        .addToQueueFromHistoryMenu: 87,
        .scrollMenuToHighlight: 21,
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings.
        .pickArtistInList: 1332,
        // The window lays out again as each read of the page answers, in
        // seven turns. 4 of the questions place the strip that covers the
        // gap above the page's section headings.
        .pickComposerInList: 724,
        .goBackToArtistList: 77,
        .openSeeAll: 1166,
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings.
        .goBackFromSeeAll: 1129,
        .goBackFromPersonPage: 273,
        // The albums view, a child view whose layout counts on its own, asks 36.
        .openAlbumFromPersonPage: 619,
        // The sheet lays out in five turns as it attaches and as the
        // person's head and texts answer, and each layout asks again its five
        // buttons, three source menus and bio field. Save's own view asks
        // 9 of them.
        .editPerson: 621,
        .cancelPersonEdit: 52,
        .addOtherName: 226,
        .savePerson: 74,
        // The sheet lays out whole in each of its five turns, as it attaches
        // and as the kept pictures and the sources answer. Each layout asks
        // the header's two buttons about 27 size questions as the stacks
        // around them measure their flexibility, and each button asks its
        // face for its alignment guides.
        .browsePersonSources: 1210,
        // The search field and the sheet's two buttons answer most of the
        // questions, in the three turns in which the sheet attaches and the
        // catalog's artists answer.
        .openLinkCatalogSheet: 857,
        .openMergeSheet: 697,
        .findMergePerson: 117,
        .pickMergePerson: 59,
        .previewMerge: 244,
        .mergePerson: 16,
        .openWorkFromComposerPage: 641,
        .openPartFromComposerPage: 641,
        .openPartFromWorkPage: 194,
        // The window lays out in seven turns as the grid replaces the work's
        // page, scrolls to the album and opens its detail, and the main
        // window's root answers about 11 questions in each.
        .openReleaseFromWorkPage: 705,
        // 36 of the questions are the albums view's. The window lays out in
        // seven turns, as for a release on the work's page. The eight track
        // rows lay out in hosting views of their own, and their views
        // (MacTrackLead, MacTrackRow, TrackRowView, Stars and ShadowedFace)
        // ask 227 of the questions. Repeats give the same count.
        .openAlbumFromRecording: 736,
        .showRecordingCredits: 342,
        // The window lays out in seven turns as the composer's page replaces
        // the work's page and its head, links, sections and covers answer.
        // 4 of the questions place the strip that covers the gap above the
        // composer page's section headings.
        .backFromWorkPage: 812,
    ]
}
