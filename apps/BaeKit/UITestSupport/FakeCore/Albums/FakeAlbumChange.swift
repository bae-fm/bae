#if DEBUG
    import BaeKit

    /// The next album or storage answer a test supplies for a successful write.
    public enum FakeAlbumChange: Sendable {
        case rating(BridgeAlbumRating)
        case storage(BridgeReleaseStorageBand)
        case delete
        case refuseDelete(BridgeError)
    }
#endif
