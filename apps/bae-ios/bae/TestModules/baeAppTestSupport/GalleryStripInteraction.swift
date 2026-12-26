/// The changes that move the shown thumbnail along the gallery's strip, after
/// which the strip puts it back at its centre.
enum GalleryStripInteraction {
    /// A picture arrives and widens its thumbnail before the shown one.
    case widenedThumbnail
    /// The screen takes another width.
    case newWidth
}
