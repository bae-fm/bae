/// What the person does to open a release's pictures and to move a zoomed
/// picture.
enum PictureInteraction: Hashable, Sendable {
    /// A click on the cover opens the release's pictures.
    case browseImages
    /// A drag moves the lightbox's zoomed picture with the pointer.
    case dragZoomedPicture
    /// A scroll moves the lightbox's zoomed picture.
    case scrollZoomedPicture
    /// A drag from beside the lightbox's zoomed picture moves nothing.
    case dragBesideZoomedPicture
    /// A drag from an arrow over the lightbox's zoomed picture moves nothing.
    case dragArrowOverZoomedPicture
}
