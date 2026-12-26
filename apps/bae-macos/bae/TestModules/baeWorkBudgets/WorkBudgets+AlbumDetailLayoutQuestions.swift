extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of an album's
    /// detail and page, their releases and tracks.
    static let albumDetailLayoutQuestionTotals: [Interaction: Int] = [
        .lateDelete(.refuseReleaseAfterClose): 59,
        .lateDelete(.refuseAlbumAfterClose): 59,
        .lateDelete(.finishReleaseOverAnotherAlbum): 328,
        // In the Library alone, 20 of the questions are the albums view's.
        .openAlbumDetail: 773,
        .changeAlbumDetail: 126,
        .closeAlbumDetailByButton: 80,
        .closeMenuOverClosingDetail: 0,
        .closeAlbumDetailByCard: 64,
        .switchAlbumDetailInRow: 301,
        .switchAlbumDetailToAnotherRow: 409,
        // Narrowing lays the open detail's track rows out at the new width.
        .resizeWindowOverAlbumDetail: 206,
        .scrollPastAlbumDetail: 0,
        .clickDetailOverPinnedStrip: 0,
        .deleteOpenAlbum: 0,
        .failDeleteAlbum: 0,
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
        .heartListedTrack: 59,
        .refuseListedTrackHeart: 0,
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
        .openAlbumPageMenu: 69,
        .leaveTrackRow: 0,
        .passOverTrackRow: 0,
        .restOnTrackRow: 0,
        .pauseFromTrackLead: 0,
        .resumeFromTrackLead: 0,
        .shortenTrackList: 112,
        .resizeAlbumPage: 1241,
        .scrollAlbumPage: 1440,
        .flashTrackRow: 0,
        .hoverLinkedName: 0,
        // the picked release lists four tracks
        .chooseRelease: 170,
        .chooseReleaseThatFails: 53,
        .retryAlbumPageRead: 182,
        .albumPageReadAgain: 182,
        .clearPickedTracks: 0,
        .details(.close): 116,
        .exportRelease: 78,
        .details(.open): 328,
        .details(.openCatalog): 0,
        .details(.openWhoseReadFails): 84,
        .details(.showFailureCauses): 8,
        .details(.releaseLeft): 0,
        // The popover closes, and the work's page lays out once for its
        // head, once for its other reads and once for the Back button's
        // title, which the fake core answers in frames of their own. The
        // grid's open album detail under the page, whose track column is an
        // AppKit view, lays out its head, artists and panel once in the
        // count (21 questions). Repeats give the same count.
        .openFromTrackCredits: 776,
        // As for Credits, with the sheet in place of the popover.
        .details(.openWork): 973,
        .pickTrack: 0,
        .pickTrackRange: 0,
        .saveAlbumAs: 78,
        .saveTrackAs: 55,
        // The menu's panel answers the questions, and the alert adds none.
        .refuseTrackSaveName: 39,
        .refuseTrackSave: 39,
        .changeSavePanelFormat: 0,
        // a ceiling: some runs draw the popover's credits a second time
        .showTrackCredits: 213,
    ]
}
