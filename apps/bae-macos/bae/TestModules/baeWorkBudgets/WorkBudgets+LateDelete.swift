/// A delete asked from an album's page that core answers after the person
/// moved on.
enum LateDeleteInteraction: Hashable, Sendable {
    /// Delete release, then Close: core refuses the delete, and the app's
    /// alert says so.
    case refuseReleaseAfterClose
    /// Delete album…, then Close: core refuses the delete, and the app's
    /// alert says so.
    case refuseAlbumAfterClose
    /// Delete release, then a click on another album's card: the release is
    /// deleted, and the other album's page stays open.
    case finishReleaseOverAnotherAlbum
}
