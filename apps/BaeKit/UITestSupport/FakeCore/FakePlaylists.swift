#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The playlists area of a `FakeAppHandle`: reads that answer nothing, for
    /// the screens that list the library's playlists.
    public final class FakePlaylists: BridgePlaylists, @unchecked Sendable {
        private let line: OwedAnswers

        public init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgePlaylists.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        public override func subscribePlaylists() -> PlaylistsSubscription {
            SilentPlaylists(line: line)
        }

        public override func subscribePlaylistAddTargets()
            -> PlaylistAddTargetsSubscription
        {
            SilentPlaylistAddTargets(line: line)
        }

        public override func subscribePlaylistCount(own: Bool)
            -> PlaylistCountSubscription
        {
            SilentPlaylistCount(line: line)
        }

        public override func subscribeCanCreatePlaylist()
            -> CanCreatePlaylistSubscription
        {
            SilentCanCreatePlaylist(line: line)
        }
    }
#endif
