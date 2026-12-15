/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static let layoutQuestionTotals: [Interaction: Int] = [
        .openSyncSettings: 1210,
        .showRestoreCode: 971,
        // a ceiling: the highest of the runs, whose counts differ
        .openAlbumDetail: 3833,
        .changeAlbumDetail: 4359,
        // a ceiling: the highest of the runs, whose counts differ
        .searchCatalog: 2528,
        .closeAlbumDetailByButton: 120,
        .closeAlbumDetailByCard: 112,
        .switchAlbumDetailInRow: 440,
        .switchAlbumDetailToAnotherRow: 524,
        .showArtists: 1736,
        .showComposers: 1630,
        .showAlbums: 1573,
        .reverseAlbumSort: 200,
        .addAlbumSortCriterion: 1549,
        .changeAlbumSortField: 1565,
        .removeAlbumSortCriterion: 388,
        .reverseArtistSort: 190,
        .changeArtistSortField: 1546,
        .reverseComposerSort: 163,
        .groupAlbumsByArtist: 318,
        .ungroupAlbums: 240,
        .scrollAlbumGrid: 52,
        .scrollGroupedAlbumGrid: 75,
        .openArtistFromGridHeading: 2727,
        .openArtistFromPinnedStrip: 2198,
        .pickAlbumCard: 110,
        .unpickAlbumCard: 116,
        .pickAlbumCardRange: 116,
        .playAlbumFromCardMenu: 369,
        .addAlbumToQueueFromCardMenu: 32,
        .addAlbumNextFromCardMenu: 32,
        .askToDeleteAlbumFromCardMenu: 2032,
        .deleteAlbum: 2292,
        .focusSearchFromViewMenu: 106,
        .focusSearchByClick: 92,
        // SwiftUI repeats layout as the results card measures its content.
        .typeSearch: 1261,
        .typeSearchWithNoMatches: 894,
        .openSearchAlbum: 2566,
        // SwiftUI repeats layout as the grid replaces Import.
        .openSearchAlbumFromImport: 1604,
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
        .cancelNewPlaylist: 2312,
        .chooseRelease: 376,
        .clearPickedTracks: 40,
        .closeDetails: 2336,
        // a ceiling: the highest of the runs, whose counts differ
        .exportRelease: 2360,
        // a ceiling: the highest of the runs, whose counts differ
        .manageStorage: 5010,
        .newPlaylistWithTrack: 5459,
        // a ceiling: the highest of the runs, whose counts differ
        .openArtistFromAlbum: 2502,
        // a ceiling: the highest of the runs, whose counts differ
        .openArtistFromDetails: 5129,
        .openDetails: 2729,
        .openFromTrackCredits: 2180,
        // a ceiling: the highest of the runs, whose counts differ
        .openWorkFromDetails: 3253,
        .pickTrack: 80,
        .pickTrackRange: 40,
        // a ceiling: the highest of the runs, whose counts differ
        .saveAlbumAs: 2400,
        // a ceiling: the highest of the runs, whose counts differ
        .saveTrackAs: 2400,
        .showTrackCredits: 2808,
        .openHistory: 462,
        .showHistoryOfPerson: 143,
        .openAlbumFromHistoryByDoubleClick: 568,
        .openAlbumFromHistoryMenu: 568,
        .playFromHistoryMenu: 0,
        .playNextFromHistoryMenu: 28,
        .addToQueueFromHistoryMenu: 28,
        .scrollMenuToHighlight: 21,
        // a ceiling: the highest of the runs, whose counts differ
        .pickArtistInList: 3006,
        .pickComposerInList: 1011,
        .goBackToArtistList: 184,
        .openSeeAll: 4275,
        .goBackFromSeeAll: 1399,
        .goBackFromPersonPage: 986,
        .openAlbumFromPersonPage: 799,
        .editPerson: 2578,
        .cancelPersonEdit: 1417,
        .addOtherName: 226,
        .savePerson: 1400,
        .browsePersonSources: 1590,
        .openLinkCatalogSheet: 1632,
        // a ceiling: the highest of the runs, whose counts differ
        .openMergeSheet: 2810,
        .findMergePerson: 117,
        .pickMergePerson: 59,
        .previewMerge: 284,
        .mergePerson: 1491,
        .openWorkFromComposerPage: 959,  // a ceiling: the highest of the runs, whose counts differ
        .openPartFromComposerPage: 618,
        .openPartFromWorkPage: 536,  // a ceiling: the highest of the runs, whose counts differ
        .openReleaseFromWorkPage: 887,
        .openAlbumFromRecording: 880,  // a ceiling: the highest of the runs, whose counts differ
        .showRecordingCredits: 2564,
        .backFromWorkPage: 941,
    ]
}
