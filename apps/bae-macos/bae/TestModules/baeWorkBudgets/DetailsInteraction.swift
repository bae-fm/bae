/// What the person does in a release's Details sheet on the album page, and
/// what core answers while it shows.
enum DetailsInteraction: Hashable, Sendable {
    /// A click on Details opens the release's Details sheet.
    case open
    /// A click on Done closes the Details sheet.
    case close
    /// A click on a catalog's link in Details opens the catalog's page.
    case openCatalog
    /// A click on Details' Discogs data notice opens the page with the data.
    case openDiscogsNotice
    /// A click on Details opens the sheet, whose read of the release fails.
    case openWhoseReadFails
    /// Details on a Details sheet whose read failed shows the causes.
    case showFailureCauses
    /// Core answers that the release left the library while its Details
    /// sheet shows.
    case releaseLeft
    /// A click on the artist's name in Details opens the artist's page.
    case openArtist
    /// A click on a work's title in Details opens the work's page.
    case openWork
}
