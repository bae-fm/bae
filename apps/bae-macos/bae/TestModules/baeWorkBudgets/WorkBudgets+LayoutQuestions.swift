/// The size, placement and alignment questions SwiftUI may ask all the views
/// together in each interaction, as many as it asks on the run's fixture.
extension WorkBudgets {
    static func layoutQuestions(in interaction: Interaction) -> Int {
        guard let questions = layoutQuestionTotals[interaction] else {
            preconditionFailure(
                "no layout questions are counted for \(interaction)"
            )
        }
        return questions
    }

    private static let layoutQuestionTotals: [Interaction: Int] = [
        .openAlbumDetail: 3833,  // a ceiling: the highest of the runs, whose counts differ
        .changeAlbumDetail: 4359,
        .searchCatalog: 2528,  // a ceiling: the highest of the runs, whose counts differ
        .closeAlbumDetailByButton: 120,
        .closeAlbumDetailByCard: 112,
        .switchAlbumDetailInRow: 440,
        .switchAlbumDetailToAnotherRow: 524,
        .showArtists: 1736,  // a ceiling: the highest of the runs, whose counts differ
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
        .focusSearchFromViewMenu: 156,
        .focusSearchByClick: 140,
        .typeSearch: 5187,  // a ceiling: the highest of the runs, whose counts differ
        .typeSearchWithNoMatches: 1150,
        .openSearchAlbum: 2901,
        .openSearchAlbumFromImport: 1901,
        .openSearchTrack: 3008,
        .openSearchArtist: 1979,
        .openSearchComposer: 2125,
        .openSearchWork: 1777,
        .addAlbumToQueue: 3236,  // a ceiling: the highest of the runs, whose counts differ
        .addPickedToPlaylist: 2390,  // a ceiling: the highest of the runs, whose counts differ
        .addPickedToQueue: 2968,  // a ceiling: the highest of the runs, whose counts differ
        .addTrackToPlaylist: 2519,
        .addTrackToQueue: 2870,  // a ceiling: the highest of the runs, whose counts differ
        .clearAlbumRating: 2444,
        .clearTrackRating: 2313,
        .deleteAlbumFromPage: 6291,  // a ceiling: the highest of the runs, whose counts differ
        .deleteRelease: 5786,
        .heartAlbum: 2757,
        .heartTrack: 2610,
        .playAlbum: 911,  // a ceiling: the highest of the runs, whose counts differ
        .playAlbumNext: 3272,  // a ceiling: the highest of the runs, whose counts differ
        .playFromTrack: 836,  // a ceiling: the highest of the runs, whose counts differ
        .playPickedNext: 2968,  // a ceiling: the highest of the runs, whose counts differ
        .playPickedTracks: 3832,  // a ceiling: the highest of the runs, whose counts differ
        .playTrackFromMenu: 3130,  // a ceiling: the highest of the runs, whose counts differ
        .playTrackNext: 2886,
        .rateAlbum: 2482,  // a ceiling: the highest of the runs, whose counts differ
        .rateTrack: 2460,  // a ceiling: the highest of the runs, whose counts differ
        .setPrimaryRelease: 2682,  // a ceiling: the highest of the runs, whose counts differ
        .shuffleAlbum: 3300,  // a ceiling: the highest of the runs, whose counts differ
        .unheartAlbum: 2699,  // a ceiling: the highest of the runs, whose counts differ
        .unheartTrack: 2470,  // a ceiling: the highest of the runs, whose counts differ
        .browseImages: 1282,
        .cancelNewPlaylist: 2312,  // a ceiling: the highest of the runs, whose counts differ
        .chooseRelease: 376,
        .clearPickedTracks: 40,
        .closeDetails: 2336,
        .exportRelease: 2360,  // a ceiling: the highest of the runs, whose counts differ
        .manageStorage: 5010,  // a ceiling: the highest of the runs, whose counts differ
        .newPlaylistWithTrack: 5459,
        .openArtistFromAlbum: 2502,  // a ceiling: the highest of the runs, whose counts differ
        .openArtistFromDetails: 5129,  // a ceiling: the highest of the runs, whose counts differ
        .openDetails: 2729,
        .openFromTrackCredits: 2180,
        .openWorkFromDetails: 3253,  // a ceiling: the highest of the runs, whose counts differ
        .pickTrack: 80,
        .pickTrackRange: 40,
        .saveAlbumAs: 2400,  // a ceiling: the highest of the runs, whose counts differ
        .saveTrackAs: 2400,  // a ceiling: the highest of the runs, whose counts differ
        .showTrackCredits: 2808,
    ]
}
