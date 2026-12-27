/// What the person does in the Change cover sheet of a release and in the
/// lightbox it opens.
enum CoverSheetInteraction: Hashable, Sendable {
    /// A press on a tile, and on another before the first's gallery arrives.
    case pressTwoTiles
    /// Return saves the picture in the preview.
    case saveWithReturn
    /// An arrow key shows the picture beside the one in the preview.
    case browseWithArrow
    /// Done closes the sheet while it looks up the catalogs.
    case closeDuringLookup
    /// An arrow key steps round the ends of a long gallery.
    case goRoundWithArrow
    /// A click on a step that is off does nothing.
    case clickStepThatIsOff
    /// A scroll of the list of pictures brings more of them near the view.
    case scrollPictures
    /// Space opens no lightbox with no picture.
    case pressSpaceWithoutPictures
    /// Space opens the lightbox on the preview's picture.
    case openLightboxWithSpace
    /// Done closes the lightbox its picture left.
    case closeEmptiedLightbox
    /// Escape closes the lightbox its picture came back to.
    case closeReturnedLightbox
    /// A double click on a tile that is off while a cover saves does nothing.
    case doubleClickTileThatIsOff
    /// A click on the Discogs data notice opens the page with the pictures.
    case clickDiscogsNotice
}
