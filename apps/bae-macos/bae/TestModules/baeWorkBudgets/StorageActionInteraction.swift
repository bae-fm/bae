/// Actions the person can take in a release's Storage sheet on the album page.
enum StorageActionInteraction: Hashable, Sendable {
    /// Pin queues the release's files to download to this Mac.
    case pinRelease
    /// Cancel pinning ends a pin that waits in the download queue.
    case cancelPinning
    /// Unpin asks before it removes the release's files from this Mac.
    case askToUnpinRelease
    /// Move to cloud asks before it moves the release.
    case askToMoveReleaseToCloud
}
