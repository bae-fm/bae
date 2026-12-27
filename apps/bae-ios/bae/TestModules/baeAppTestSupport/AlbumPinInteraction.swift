/// An interaction with a release's pin, which one interaction test performs.
enum AlbumPinInteraction: Hashable {
    /// A tap on Pin on a release's album page pins it.
    case pin
    /// A tap on Unpin asks whether to unpin the release.
    case askToUnpin
    /// Unpin on the question unpins the release.
    case unpin
    /// Unpin on the question, for a release that no longer offers it.
    case refuseUnpin
    /// Tapping Cancel removes the release’s pending pin.
    case cancel
    /// Tapping Retry queues the release’s pin again.
    case retry
}
