/// What the person does on a person's page and on its whole lists.
enum PersonPageInteraction: Hashable, Sendable {
    /// A click on a link to a site bae does not name asks before it opens.
    case askAboutLink
    /// Cancel on the question about a link.
    case cancelLink
    /// Open on the question about a link.
    case openLink
    /// A click on the notice about Discogs' data opens the page with the data.
    case openDiscogsNotice
    /// A click on a member's row opens that person's page.
    case openMember
    /// An open page's header answers again with a name core downloaded.
    case showDownloadedName
    /// Back over a member's page shows the person's page again.
    case goBackFromMember
    /// A click on an album the library lacks opens its page.
    case openLackedAlbum
    /// Back over that page shows the person's page again.
    case goBackFromLackedAlbum
    /// A click on a work the library lacks opens its page.
    case openLackedWork
    /// Back over that page shows the person's page again.
    case goBackFromLackedWork
    /// A click on a work the library holds, on a lacked album's page.
    case openHeldWorkFromLackedAlbum
    /// A click on a work the library lacks, on a lacked album's page.
    case openLackedWorkFromLackedAlbum
    /// A click on a part the library holds, on a lacked work's page.
    case openHeldPart
    /// A click on a part the library lacks, on a lacked work's page.
    case openLackedPart
    /// View in library on a lacked album's page, once the library holds it.
    case viewGainedAlbum
    /// View in library on a lacked work's page, once the library holds it.
    case viewGainedWork
    /// More under a cut bio.
    case showWholeBio
    /// A click on the round picture opens the person's pictures.
    case openPictures
    /// The right arrow key shows the next of them.
    case showNextPicture
    /// Escape closes them.
    case closePictures
    /// Details beside a whole list that failed to read.
    case showSeeAllFailureDetails
}
