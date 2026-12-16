#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The playlists that a track can be added to, which never change: a pull waits until the caller cancels it.
    public final class SilentPlaylistAddTargets: PlaylistAddTargetsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<[BridgePlaylistCard]>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "PlaylistAddTargetsSubscription"
            )
            super.init(noHandle: PlaylistAddTargetsSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> [BridgePlaylistCard] {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
