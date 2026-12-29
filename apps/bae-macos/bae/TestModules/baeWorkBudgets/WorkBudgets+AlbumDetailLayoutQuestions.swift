extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of an album's
    /// detail and page, their releases and tracks.
    static let albumDetailLayoutQuestionTotals: [Interaction: Int] = [
        .lateDelete(.refuseReleaseAfterClose): 59,
        .lateDelete(.refuseAlbumAfterClose): 59,
        .lateDelete(.finishReleaseOverAnotherAlbum): 328,
        // In the Library alone, 20 of the questions are the albums view's.
        .albumDetail(.openAlbumDetail): 773,
        .albumDetail(.changeAlbumDetail): 126,
        .albumDetail(.closeAlbumDetailByButton): 80,
        .albumDetail(.closeMenuOverClosingDetail): 0,
        .albumDetail(.closeAlbumDetailByCard): 64,
        .albumDetail(.switchAlbumDetailInRow): 301,
        .albumDetail(.switchAlbumDetailToAnotherRow): 409,
        // Narrowing lays the open detail's track rows out at the new width.
        .albumDetail(.resizeWindowOverAlbumDetail): 206,
        .albumDetail(.scrollPastAlbumDetail): 0,
        .albumDetail(.clickDetailOverPinnedStrip): 0,
        .albumDetail(.deleteOpenAlbum): 0,
        .albumDetail(.failDeleteAlbum): 0,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.addAlbumToQueue): 3236,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.addPickedToPlaylist): 2390,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.addPickedToQueue): 2968,
        .albumDetail(.addTrackToPlaylist): 2519,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.addTrackToQueue): 2870,
        .albumDetail(.clearAlbumRating): 2444,
        .albumDetail(.clearTrackRating): 2313,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.deleteAlbumFromPage): 6291,
        .albumDetail(.deleteRelease): 5786,
        .albumDetail(.heartAlbum): 2757,
        .albumDetail(.heartListedTrack): 59,
        .albumDetail(.refuseListedTrackHeart): 0,
        .albumDetail(.heartTrack): 2610,
        // the release picker marks the playing release with a speaker, and
        // the now playing bar shows the album's cover; a ceiling, as the main
        // window's outer views ask 26 more in some runs than in others, over
        // the same number of layout turns
        .albumDetail(.playAlbum): 1127,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.playAlbumNext): 3272,
        // the release picker marks the playing release with a speaker; a
        // ceiling, as some runs split the play's steps over two turns more
        .albumDetail(.playFromTrack): 1035,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.playPickedNext): 2968,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.playPickedTracks): 3832,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.playTrackFromMenu): 3130,
        .albumDetail(.playTrackNext): 2886,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.rateAlbum): 2482,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.rateTrack): 2460,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.setPrimaryRelease): 2682,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.shuffleAlbum): 3300,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.unheartAlbum): 2699,
        // a ceiling: the highest of the runs, whose counts differ
        .albumDetail(.unheartTrack): 2470,
        .albumDetail(.openAlbumPageMenu): 69,
        .albumDetail(.leaveTrackRow): 0,
        .albumDetail(.passOverTrackRow): 0,
        .albumDetail(.restOnTrackRow): 0,
        .albumDetail(.pauseFromTrackLead): 0,
        .albumDetail(.resumeFromTrackLead): 0,
        .albumDetail(.shortenTrackList): 112,
        .albumDetail(.resizeAlbumPage): 1241,
        .albumDetail(.scrollAlbumPage): 1440,
        .albumDetail(.flashTrackRow): 0,
        .albumDetail(.startTrackSave): 0,
        .albumDetail(.endTrackSave): 0,
        .albumDetail(.hoverLinkedName): 0,
        // the picked release lists four tracks
        .albumDetail(.chooseRelease): 170,
        .albumDetail(.chooseReleaseThatFails): 53,
        .albumDetail(.retryAlbumPageRead): 182,
        .albumDetail(.albumPageReadAgain): 182,
        .albumDetail(.clearPickedTracks): 0,
        .details(.close): 0,
        .albumDetail(.exportRelease): 78,
        .details(.open): 164,
        .details(.openCatalog): 0,
        .details(.openDiscogsNotice): 0,
        .albumDetail(.openDiscogsNotice): 0,
        .details(.openWhoseReadFails): 84,
        .details(.showFailureCauses): 8,
        .details(.releaseLeft): 0,
        // The popover closes, and the work's page lays out once for its
        // head, once for its other reads and once for the Back button's
        // title, which the fake core answers in frames of their own. Repeats
        // give the same count.
        .albumDetail(.openFromTrackCredits): 341,
        // As for Credits, with the sheet in place of the popover.
        .details(.openWork): 341,
        .albumDetail(.pickTrack): 0,
        .albumDetail(.pickTrackRange): 0,
        .albumDetail(.saveAlbumAs): 78,
        .albumDetail(.saveTrackAs): 55,
        // The menu's panel answers the questions, and the alert adds none.
        .albumDetail(.refuseTrackSaveName): 39,
        .albumDetail(.refuseTrackSave): 39,
        .albumDetail(.changeSavePanelFormat): 0,
        // a ceiling: some runs draw the popover's credits a second time
        .albumDetail(.showTrackCredits): 213,
    ]
}
