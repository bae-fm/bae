#if DEBUG
    import BaeKit

    /// The next album or storage answer a test supplies for a successful write.
    public enum FakeAlbumChange: Sendable {
        case rating(BridgeAlbumRating)
        case trackRating(BridgeTrackRating)
        case primaryRelease([FakeAlbumPage])
        case deleteRelease([FakeAlbumPage])
        case storage(BridgeReleaseStorageBand)
        case delete
        case refuseDelete(BridgeError)
    }
#endif
