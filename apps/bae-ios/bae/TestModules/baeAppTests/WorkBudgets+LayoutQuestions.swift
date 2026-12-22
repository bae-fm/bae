/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture.
///
/// The totals of the interactions on a pushed page and its sheets count the
/// questions SwiftUI asks the list under the page too, such as the album grid:
/// the list stays in the view tree while covered, so that Back and a
/// swipe-back show its rows at once.
extension WorkBudgets {
    static let layoutQuestionTotals: [Interaction: Int] = [
        // Each library row's More menu asks its confirmation in place, so the
        // welcome's screens ask the questions of those menus.
        .openAddLibrary: 235,
        .openWelcomeCode: 630,
        .openWelcomeCodeOnEmptyDevice: 309,
        .typeWelcomeCode: 99,
        .submitInvalidWelcomeCode: 197,
        // The welcome's library rows, with their More menus, are under the
        // scanner and ask the same questions as on `.openAddLibrary`.
        .openWelcomeScanner: 155,
        // The scanner closes onto the welcome, whose library rows' More menus
        // ask their confirmation in place.
        .closeWelcomeScanner: 271,
        .openAlbumDetail: 473,
        .openHistory: 369,
        .openEmptyHistory: 240,
        .showAPersonsPlays: 139,
        .showAPersonWithNoPlays: 144,
        .openPlayedAlbum: 548,
        .openLibraries: 345,
        .leaveLibraries: 128,
        .openLibraryDetails: 481,
        .askToRemoveLibrary: 391,
        .removeLibrary: 362,
        // 2 of the questions are from `IosScreen`'s stack of its content.
        // The library list's rows, with their More menus, and the album grid
        // under the list ask 426 questions; the count is the same in each run.
        .switchLibrary: 426,
        // The total covers the screens from the library closing to the welcome
        // asking about the removal. Repeated runs ask the same total, so a
        // higher one comes from a change to the views on those screens, not
        // from timing. The library rows and their More menus ask more than
        // half of it. As for switching, 2 are from `IosScreen`'s stack.
        .removeOpenLibrary: 1918,
        .openTransferActivity: 310,
        .closeTransferActivity: 186,
        .openPinningFromActivity: 647,
        .pausePinningFromActivity: 80,
        .resumePinningFromActivity: 80,
        .openSyncFromActivity: 791,
        .showActivityProblem: 217,
        .dismissActivityProblem: 79,
        .pausePinQueue: 61,
        .resumePinQueue: 61,
        .retryPinQueue: 128,
        .retryPin: 128,
        .showPinFailure: 31,
        // The emptied list's notice fills the scroll view in a stack over a
        // clear view as tall as the scroll view, which SwiftUI asks too.
        .cancelPin: 88,
        .choosePinsAtOnce: 29,
        .leavePinning: 122,
        .openStorageReleases: 370,
        .filterStoragePinned: 46,
        .filterStorageAll: 46,
        .filterStorageNotPinned: 49,
        .leaveStorageReleases: 145,
        .pinAlbumRelease: 116,
        .askToUnpinAlbumRelease: 236,
        .unpinAlbumRelease: 10,
        .closeAlbumByBackButton: 124,
        .closeAlbumBySwipe: 124,
        // With Search open, the totals of Search's interactions count the
        // questions SwiftUI asks the search bar, which the bar's own count
        // names.
        .openSearch: 206,
        .searchForAlbum: 112,
        // The column under the search field asks the notice its height in
        // the room left and its own height, to fill the room by layout.
        .searchWithNoMatches: 84,
        // The results list and the notice that replaces it each ask their
        // questions in the one turn that swaps them; the count is the same in
        // each run.
        .replaceSearchQuery: 81,
        .clearSearch: 310,
        .cancelSearch: 361,
        .openAlbumFromSearch: 474,
        .showAlbums: 315,
        .showArtists: 199,
        .showComposers: 199,
        .groupAlbumsByArtist: 130,
        .ungroupAlbums: 161,
        .sortAlbumsByTitle: 90,
        .sortAlbumsByArtist: 90,
        .sortAlbumsByYear: 90,
        .sortAlbumsByDateAdded: 90,
        .reverseAlbumSort: 90,
        .sortArtistsByName: 59,
        .sortArtistsByAlbumCount: 59,
        .reverseArtistSort: 59,
        .sortComposersByName: 59,
        .sortComposersByWorkCount: 59,
        .sortComposersByReleaseCount: 59,
        .reverseComposerSort: 59,
        .shuffleLibrary: 153,
        .openPersonMenu: 32,
        .searchAcrossSections: 134,
        .openArtistFromGroup: 369,
        .openArtistFromSearch: 353,
        .openTrackFromSearch: 557,
        .openWorkFromSearch: 196,
        .openComposerFromSearch: 347,
        .openAlbumOptions: 116,
        .playAlbum: 132,
        .shuffleAlbum: 248,
        .playAlbumTrack: 132,
        .playTrackFromAlbumMenu: 132,
        .playAlbumNext: 124,
        .addAlbumToQueue: 124,
        .playAlbumTrackNext: 22,
        .addAlbumTrackToQueue: 22,
        .openAlbumTrackMenu: 8,
        .showAlbumTrackPlaylists: 238,
        .showAlbumTrackCredits: 240,
        .closeAlbumTrackCredits: 250,
        .openAlbumRatingChoices: 0,
        // The count runs until the rating's write ends and the page draws
        // the stars it reads back.
        .rateAlbumOnIphone: 163,
        .clearAlbumRatingOnIphone: 144,
        // The album's head face and its menu's face count the questions
        // asked of their own layers in each of their 3 layouts.
        .heartAlbumOnIphone: 238,
        .unheartAlbumOnIphone: 219,
        .cancelAlbumPin: 17,
        .retryAlbumPin: 51,
        .openAlbumReleaseChoices: 52,
        .pickAlbumRelease: 101,
        .askToDeleteAlbumOnIphone: 227,
        // The More button carries the delete question, so that its popover
        // points at the button, and SwiftUI asks 5 more questions with it
        // there.
        .deleteAlbumOnIphone: 302,
        .reportAlbumDeleteFailure: 172,
        .showAlbumDevice: 146,
        .showAlbumReleaseDetails: 86,
        .openArtistFromAlbumDetails: 448,
        .openWorkFromAlbumDetails: 320,
        // The cover's root view (CoverContent) asks 16 of the questions, as
        // many as the gallery it wraps.
        .openAlbumGallery: 394,
        // The cover's root view asks 8 of the questions, as many as the
        // gallery it wraps.
        .pickAlbumPicture: 54,
        .zoomAlbumPicture: 0,
        .closeAlbumGallery: 49,
        .openListedArtist: 509,
        .openListedComposer: 331,
        .seeAllPersonAlbums: 326,
        .closePersonSection: 94,
        .openAlbumFromPerson: 525,
        .openBandMember: 401,
        .openWorkFromPerson: 253,
        .openPartFromPerson: 248,
        .openPersonEditor: 1984,
        .cancelPersonEdit: 1072,
        .changePersonEditLanguage: 883,
        .openPersonNameSources: 372,
        .pickPersonNameSource: 355,
        .savePersonEdit: 825,
        .openPersonPictures: 1044,
        // The cover's root view (CoverContent) asks 28 of the questions, as
        // many as the picture viewer it wraps.
        .viewSourcePersonPicture: 167,
        .closePersonPictures: 586,
        .openPersonMerge: 677,
        .findPersonToMerge: 215,
        .previewPersonMerge: 475,
        .askToOpenPersonWebsite: 28,
        .openPersonWebsite: 20,
        .cancelPersonWebsite: 20,
        .openPersonOptions: 70,
        .expandPersonBio: 75,
        .openPersonBioSources: 372,
        .pickPersonBioSource: 370,
        .openPersonLinkSources: 372,
        .pickPersonLinkSource: 355,
        .typePersonOtherName: 176,
        .addPersonOtherName: 486,
        .removePersonOtherName: 581,
        .renamePersonOtherName: 176,
        .openPersonCatalogSearch: 1101,
        .typePersonCatalogSearch: 114,
        .pickPersonCatalogRecord: 1212,
        .cancelPersonMerge: 488,
        .choosePersonMergeName: 43,
        .confirmPersonMerge: 293,
        .backToPersonMergeFinder: 297,
        // As for a source's picture: the cover's root view asks 28.
        .viewKeptPersonPicture: 149,
        .closePersonPictureViewer: 24,
        .openPersonTrustedLink: 0,
        .openPersonDiscogsSearch: 1075,
        .keepSourcePersonPicture: 405,
        .removeKeptPersonPicture: 310,
        .setMainPersonPicture: 295,
        .openFullPlayer: 77,
        .resumeFromMiniPlayer: 0,
        .nextFromMiniPlayer: 39,
        .pauseInFullPlayer: 18,
        .nextInFullPlayer: 69,
        .previousInFullPlayer: 69,
        .seekInFullPlayer: 12,
        .setVolume: 0,
        .setRepeat: 18,
        .closeFullPlayer: 17,
        .openTrackMenu: 26,
        // The now-playing bar and its artwork ask their questions as the
        // sheet of receivers opens over them; the count is the same in each run.
        .openPlayOn: 284,
        // The now-playing bar and the queue's artwork ask their questions as
        // the lanes open; the count is the same in each run.
        .openQueue: 417,
        .skipToQueueRow: 528,
        .removeFromQueue: 39,
        // Playback advances and the queue shrinks while the drop waits.
        .moveQueueRow: 129,
        .openSettingsFromMenu: 573,
        .openAbout: 240,
        .chooseTone: 415,
        .openLibraryPage: 433,
        // The name sheet scrolls its section, and the scroll view asks its
        // own questions as the sheet opens.
        .openRenameLibrary: 463,
        .chooseTrackRatings: 306,
        .turnOffPauseBetweenSides: 66,
        .turnOffRestoreOnLaunch: 66,
        .chooseLoudness: 0,
        .turnOnPlayOnOtherDevices: 104,
        .turnOffPlayOnOtherDevicesWhilePlaying: 178,
        .turnOnPinOverWiFi: 39,
        .choosePinsAtOnceInSettings: 457,
        .chooseKeepUpTo: 376,
        .clearCache: 0,
        .openSyncPage: 585,
        .retrySyncNow: 0,
        .leaveSyncPageWhileReconnecting: 26,
        .openS3KeySheetFromSignIn: 501,
        .openS3KeySheet: 492,
        .replaceS3Key: 544,
        .showRestoreCode: 56,
        .askResetFromCloud: 39,
        .confirmResetFromCloud: 39,
        .finishResetFromCloud: 0,
        .finishRemoval: 0,
        .leaveRemovalUnfinished: 0,
        .retryRemoval: 0,
        .retryFailedStep: 0,
        .showFailureDetails: 24,
        .openWorkPart: 163,
        .openWorkRelease: 405,
        .openNewPlaylistSheet: 206,
        .cancelNewPlaylist: 106,
        // every run asks 447, so the total comes from the views of the page
        // on this fixture, not from work that moves between run-loop turns
        .openPlaylist: 447,
        .renamePlaylist: 407,
        .deletePlaylist: 204,
        .reportPlaylistDeleteFailure: 233,
        .removePlaylistEntry: 77,
        .moveEntryByDrag: 52,
        .playPlaylist: 0,
        .shufflePlaylist: 54,
        .playFromEntry: 0,
        .addTrackToPlaylist: 111,
        // a ceiling: the first run after the app launches asks 12 more
        // than the runs after it
        .makePlaylist: 641,
        // Repeats count 528; CI's run of the whole launch counted 578 once, with
        // the code sheet laid out once more.
        .readInvite: 578,
        .joinLibrary: 231,
        // The library rows' More menus ask their confirmation in place.
        .acknowledgeEndedInvite: 271,
        .readPairingCode: 474,
        .readRestoreCodeWithoutKey: 218,
        .addS3Key: 356,
        .restoreFromCode: 490,
        .restoreSavedCode: 187,
        // Each saved code's More menu is a view of its own that carries its
        // delete question, so that the popover points at the button the
        // person tapped; about 80 of the questions are from its layer.
        .askToDeleteSavedCode: 796,
        .deleteSavedCode: 792,
        // The library row's More menu asks its confirmation in place.
        .openWelcomeLibraryDetails: 491,
        // The library row's More menu asks its confirmation in place.
        .askToRemoveWelcomeLibrary: 1044,
        // the count of each of 10 repeats of the case
        .removeWelcomeLibrary: 1046,
        .people(.openPeople): 534,
        .people(.addDeviceFromMenu): 705,
        .people(.inviteFromMenu): 1304,
        .people(.removePicture): 124,
        .people(.openYourName): 406,
        .people(.saveName): 401,
        .people(.openListeningHistory): 258,
        .people(.chooseHistorySharing): 0,
        .people(.openPerson): 230,
        .people(.changeRole): 34,
        .people(.askToRemovePerson): 8,
        .people(.removePerson): 312,
        .people(.openDevices): 395,
        .people(.showRemovedDevices): 53,
        .people(.addDevice): 196,
        .people(.approveDevice): 100,
        .people(.declineDevice): 0,
        .people(.askToRemoveDevice): 84,
        .people(.removeDevice): 53,
        .people(.confirmCutOff): 14,
        .people(.confirmCutOffTooEarly): 26,
        .people(.confirmCutOffWhileSyncing): 26,
        .people(.putOffCutOff): 14,
        .people(.retryCutOff): 14,
        .people(.putOffCutOffRetry): 14,
        .people(.closeProviderStep): 1,
        .people(.keepInvite): 0,
        .people(.closeInvite): 236,
        .people(.dismissRefusedInvite): 40,
        .people(.keepPerson): 0,
        .people(.keepDevice): 14,
        .people(.closeAddDevice): 116,
        .people(.openInviteForm): 657,
        .people(.cancelInviteForm): 417,
        .people(.setInviteRole): 35,
        .people(.setInviteLifetime): 35,
        .people(.useOwnInviteKey): 94,
        .people(.useTheirInviteKey): 165,
        .people(.createInvite): 469,
        .people(.openInvite): 523,
        .people(.askToCancelInvite): 252,
        .people(.cancelInvite): 40,
        .people(.approveJoinRequest): 1,
        .people(.declineJoinRequest): 1,
        .people(.dismissAdminChange): 40,
        .openPlaylistsFromMenu: 238,
        .moveEntryUp: 52,
        .moveEntryDown: 52,
    ]
}
