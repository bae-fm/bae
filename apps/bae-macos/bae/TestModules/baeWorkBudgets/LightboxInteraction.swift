/// Actions the person can take on the lightbox.
enum LightboxInteraction: Hashable, Sendable {
    /// A click on the picture leaves the lightbox open.
    case clickPicture
    /// A click on the Discogs data notice opens the page with the picture and
    /// leaves the lightbox open.
    case clickDiscogsNotice
    /// A click on the stage beside the picture closes the lightbox.
    case clickBesidePicture
    /// A click beside the thumbnails closes the lightbox.
    case clickBesideThumbnails
    /// Retry under a failed zoom shows the picture fitted again.
    case retryZoom
    /// The forward arrow shows the next picture.
    case clickForwardArrow
    /// The arrow key on the forward arrow's side shows the next picture.
    case pressForwardArrowKey
    /// Escape closes the lightbox.
    case pressEscape
    /// Close closes the lightbox.
    case clickClose
    /// Retry under a picture that did not load loads it.
    case retryLoad
    /// Space leaves the lightbox open.
    case pressSpace
    /// A larger window keeps the picture until it is decoded for the new
    /// size.
    case resizeWindow
    /// A larger window whose picture for the new size does not load says why,
    /// with Retry.
    case failAtANewSize
    /// A larger window leaves a zoomed picture's zoom and place when the
    /// picture for the new size arrives.
    case resizeZoomedWindow
    /// A double-click and a drag move a picture whose text was not read.
    case zoomAndDragUnreadPicture
    /// A double-click whose picture's tiles are still on their way zooms it,
    /// and its screen is read once they arrive.
    case zoomBeforeTiles
    /// A double-click reads the zoomed screen once it rests, and a failed
    /// read leaves it with no text.
    case zoomToUnreadableScreen
    /// A double-click and a drag before the picture's size arrives zoom and
    /// move it, and the size then grows the zoom.
    case zoomAndDragBeforeSize
    /// The Right key shows the next picture fitted after a zoom.
    case showNextAfterZoom
    /// A pinch before the picture's size arrives zooms it past the size's
    /// limit, which the size leaves.
    case pinchBeforeSize
}
