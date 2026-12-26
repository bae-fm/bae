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
        // person page's section headings. Each of the 12 tiles' places is a
        // view of its own (MacArtistAlbumSlot), which takes 11 questions.
        // A place takes its album's id as the albums arrive, so that the page
        // can keep it on top, and SwiftUI asks each counted view of the new
        // tile (MacArtistAlbumTile, Artwork, ArtworkPicture and
        // StableOptionalText) one question more.
        .pickArtistInList: 660,
        // The window lays out again as each read of the page answers. 4 of the
        // questions place the strip that covers the gap above the page's
        // section headings. The work's preview is in a stack that lays out
        // each of its rows, so that the sections under it stay where they
        // are, and SwiftUI asks each counted view of the row one question
        // more than in a lazy stack.
        .pickComposerInList: 187,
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
        // The page's twelve tiles lay out at their new width, and each tile's
        // place (MacArtistAlbumSlot) takes 5 questions.
        .resizePersonPage: 460,
        // The twelve tiles lay out in one column fewer and read their covers,
        // and each tile's place takes 10 questions.
        .resizePersonPageAcrossColumns: 881,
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
        // The paragraph lays out at its whole height, and asks one question
        // more for the page to keep its place. The tiles under it move down:
        // SwiftUI places again the 8 places (MacArtistAlbumSlot) of the tiles
        // on screen, and the 8 empty places those replaced as the albums
        // arrived, which its lazy grid keeps.
        .personPage(.showWholeBio): 61,
        // Details lays out as its alert opens.
        .personPage(.showSeeAllFailureDetails): 8,
    ]
}
