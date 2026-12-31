/// An interaction with the lightbox over a person's page, which one
/// interaction test performs.
enum PersonLightboxInteraction: Hashable {
    /// Tapping the round picture opens the person's pictures.
    case open
    /// Tapping a thumbnail shows that picture.
    case pickThumbnail
    /// Tapping Close returns to the page.
    case close
}
