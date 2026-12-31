extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the pages
    /// of artists, composers and works.
    static let personAndWorkPagesLayoutQuestionTotals: [Interaction: Int] = [
        // The window lays out as the artist's page replaces the grid and as
        // its reads and covers answer. Repeats give the same count.
        .personAndWorkPages(.openArtistFromGridHeading): 586,
        // As for a grid heading.
        .personAndWorkPages(.openArtistFromPinnedStrip): 586,
        // The highest count of repeated runs.
        .personAndWorkPages(.openArtistFromAlbum): 86,
        // As for the artist's name on the album's page.
        .details(.openArtist): 86,
        // Each of the 12 tiles' places is a view of its own
        // (MacArtistAlbumSlot), which takes 11 questions. A place takes its
        // album's id as the albums arrive, so that the page can keep it on
        // top, and SwiftUI asks each counted view of the new tile
        // (MacArtistAlbumTile, Artwork, ArtworkPicture and
        // StableOptionalText) one question more.
        .personAndWorkPages(.pickArtistInList): 660,
        // The window lays out again as each read of the page answers. The
        // work's preview is in a stack that lays out each of its rows, so that
        // the sections under it stay where they are, and SwiftUI asks each
        // counted view of the row one question more than in a lazy stack.
        .personAndWorkPages(.pickComposerInList): 187,
        // Back adds a fresh MacContentUnavailable for the Artists title
        // inside MacLibraryArtistsDetail's full-size frame. SwiftUI asks the title
        // 7 questions, one more than the pane's 6. With 4 each for the page
        // and its background that makes 21 in one turn. CI counted 20–21
        // in one turn, and three repeats counted 21 with no work on the rows.
        .personAndWorkPages(.goBackToArtistList): 21,
        // Each tile's place is a view of its own (MacArtistAlbumSlot), whose
        // questions count.
        .personAndWorkPages(.openSeeAll): 1174,
        // Each tile's place is a view of its own (MacArtistAlbumSlot), whose
        // questions count.
        .personAndWorkPages(.goBackFromSeeAll): 615,
        // The grid shows again. Its heading counts its controls as a view of
        // their own (MacLibraryHeadingControls), which asks 15 of these
        // questions.
        .personAndWorkPages(.goBackFromPersonPage): 234,
        .libraryBrowse(.goBackInTheHeadingToAPage): 0,
        .libraryBrowse(.openRow): 0,
        .libraryBrowse(.pressRowWords): 0,
        .libraryBrowse(.removeRow): 0,
        // The albums view, a child view whose layout counts on its own, asks 4,
        // and the grid's heading controls, which count as a view of their own
        // (MacLibraryHeadingControls), ask 10 in the runs with the highest
        // total. Repeats give the same count.
        .personAndWorkPages(.openAlbumFromPersonPage): 456,
        // The retried cover's picture view draws, which asks SwiftUI nothing.
        .personAndWorkPages(.retryTileCover): 0,
        // The rows that scroll into view lay out.
        .personAndWorkPages(.scrollPeopleList): 124,
        // The list's rows lay out as they take the failure's place.
        .personAndWorkPages(.retryFailedArtists): 93,
        // The page's twelve tiles lay out at their new width, and each tile's
        // place (MacArtistAlbumSlot) takes 5 questions.
        .personAndWorkPages(.resizePersonPage): 460,
        // The twelve tiles lay out in one column fewer and read their covers,
        // and each tile's place takes 10 questions.
        .personAndWorkPages(.resizePersonPageAcrossColumns): 881,
        .personAndWorkPages(.openWorkFromComposerPage): 329,
        .personAndWorkPages(.openPartFromComposerPage): 329,
        .personAndWorkPages(.openPartFromWorkPage): 9,
        // The window lays out in three turns as the grid replaces the work's
        // page, scrolls to the album and opens its detail.
        .personAndWorkPages(.openReleaseFromWorkPage): 444,
        // The window lays out in three turns, as for a release on the work's
        // page. The eight track rows lay out in hosting views of their own,
        // whose views count. Repeats give the same count.
        .personAndWorkPages(.openAlbumFromRecording): 474,
        .personAndWorkPages(.showRecordingCredits): 198,
        // The window lays out in four turns as the composer's page replaces
        // the work's page and its head, links, sections and covers answer.
        // Repeats give the same count.
        .personAndWorkPages(.backFromWorkPage): 208,
        // The question opens in a window of its own, over a page that lays
        // out nothing for it.
        .personPage(.askAboutLink): 0,
        .personPage(.cancelLink): 0,
        .personPage(.openLink): 0,
        .personPage(.openDiscogsNotice): 0,
        // The member's page lays out as it takes the person's place and as
        // its reads answer, and 3 of the questions place the marks of no
        // height that keep a place on the page. Repeats give the same count.
        .personPage(.openMember): 161,
        // The page's header, which no count names, takes the new line, and
        // the sections under it move without being asked their size.
        .personPage(.showDownloadedName): 0,
        // The person's page lays out as it takes the member's place beside
        // the artists list, and as its reads answer.
        .personPage(.goBackFromMember): 294,
        // The paragraph lays out at its whole height, and asks one question
        // more for the page to keep its place. The tiles under it move down:
        // SwiftUI places again the 8 places (MacArtistAlbumSlot) of the tiles
        // on screen, and the 8 empty places those replaced as the albums
        // arrived, which its lazy grid keeps.
        .personPage(.showWholeBio): 61,
        // The lightbox lays out its stage, its caption and the strip's three
        // thumbnails, in a window of its own over the page.
        .personPage(.openPictures): 86,
        // The stage lays out the next picture's ring, then the picture.
        .personPage(.showNextPicture): 12,
        .personPage(.closePictures): 0,
        // Details lays out as its alert opens.
        .personPage(.showSeeAllFailureDetails): 8,
        // The album's page lays out as it takes the person's place and as its
        // read answers with the head, the links, the tracks and the credits
        // with their works.
        .personPage(.openLackedAlbum): 241,
        // The person's page lays out as it takes the album's place beside the
        // artists list, with the tiles of its albums and the rows of its
        // works, and as its reads answer.
        .personPage(.goBackFromLackedAlbum): 550,
        // The work's page lays out as it takes the person's place and as its
        // read answers with the head, the two headings, the writer's row, the
        // parts' rows and the link.
        .personPage(.openLackedWork): 306,
        // The person's page lays out as it takes the work's place beside the
        // artists list, as going back from a lacked album's page does.
        .personPage(.goBackFromLackedWork): 550,
        // The library's work page lays out as it takes the lacked page's
        // place and as its read answers.
        .personPage(.openHeldWorkFromLackedAlbum): 14,
        .personPage(.openHeldPart): 14,
        .personPage(.viewGainedWork): 14,
        // The lacked work's page lays out as opening it from a person's page
        // does.
        .personPage(.openLackedWorkFromLackedAlbum): 306,
        .personPage(.openLackedPart): 306,
        // The grid takes the lacked page's place and opens the album with its
        // eight tracks.
        .personPage(.viewGainedAlbum): 549,
    ]
}
