extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the pages
    /// of artists, composers and works.
    static let personAndWorkPagesLayoutQuestionTotals: [Interaction: Int] = [
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings.
        .openArtistFromGridHeading: 1399,
        // As for a grid heading.
        .openArtistFromPinnedStrip: 1399,
        // The highest count of repeated runs.
        .openArtistFromAlbum: 1598,
        // Four runs count from 2052 to 2228, as some runs split the steps
        // over more turns.
        .details(.openArtist): 2228,
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings.
        .pickArtistInList: 480,
        // The window lays out again as each read of the page answers. 4 of the questions place the strip that covers the
        // gap above the page's section headings.
        .pickComposerInList: 184,
        // Back adds a fresh MacContentUnavailable for the Artists title
        // inside MacLibraryArtistsDetail's full-size frame. SwiftUI asks the title
        // 7 questions, one more than the pane's 6. With 4 each for the page
        // and its background that makes 21 in one turn. CI counted 20–21
        // in one turn, and three repeats counted 21 with no work on the rows.
        .goBackToArtistList: 21,
        // Each tile's place is a view of its own (MacArtistAlbumSlot), whose
        // questions count.
        .openSeeAll: 1174,
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings. Each tile's place is a view of its
        // own (MacArtistAlbumSlot), whose questions count.
        .goBackFromSeeAll: 615,
        // The grid shows again. Its heading counts its controls as a view of
        // their own (MacLibraryHeadingControls), which asks 15 of these
        // questions.
        .goBackFromPersonPage: 234,
        .libraryBrowse(.goBackInTheHeadingToAPage): 0,
        .libraryBrowse(.openRow): 0,
        .libraryBrowse(.pressRowWords): 0,
        .libraryBrowse(.removeRow): 0,
        // The albums view, a child view whose layout counts on its own, asks 4,
        // and the grid's heading controls, which count as a view of their own
        // (MacLibraryHeadingControls), ask 10 in the runs with the highest
        // total. Repeats give the same count.
        .openAlbumFromPersonPage: 456,
        // The retried cover's picture view draws, which asks SwiftUI nothing.
        .retryTileCover: 0,
        // The rows that scroll into view lay out.
        .scrollPeopleList: 124,
        // The list's rows lay out as they take the failure's place.
        .retryFailedArtists: 93,
        // The page's twelve tiles lay out at their new width.
        .resizePersonPage: 400,
        // The twelve tiles lay out in one column fewer and read their covers.
        .resizePersonPageAcrossColumns: 761,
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
        // The question opens in a window of its own, over a page that lays
        // out nothing for it.
        .personPage(.askAboutLink): 0,
        .personPage(.cancelLink): 0,
        .personPage(.openLink): 0,
        // The member's page lays out as it takes the person's place and as
        // its reads answer, and 3 of the questions place the marks of no
        // height that keep a place on the page. Repeats give the same count.
        .personPage(.openMember): 161,
        // The paragraph lays out at its whole height.
        .personPage(.showWholeBio): 44,
        // Details lays out as its alert opens.
        .personPage(.showSeeAllFailureDetails): 8,
    ]
}
