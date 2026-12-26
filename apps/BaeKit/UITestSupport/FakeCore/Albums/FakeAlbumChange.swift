#if DEBUG
    import BaeKit

    /// The next album or storage answer a test supplies for a successful write.
    public enum FakeAlbumChange: Sendable {
        case rating(BridgeAlbumRating)
        case trackRating(BridgeTrackRating)
        case primaryRelease([FakeAlbumPage])
        case deleteRelease([FakeAlbumPage])
        case storage(BridgeReleaseStorageBand)
        /// A delete of an album, or of its only release, which takes the
        /// album from the library.
        case delete
        /// A write that moves, adds or removes albums of the list, as
        /// `FakeAlbums.changeList` says.
        case list
        case refuseDelete(BridgeError)
    }
#endif
