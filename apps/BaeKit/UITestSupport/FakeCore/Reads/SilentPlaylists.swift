#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The playlists of the device, which never change: a pull waits until the caller cancels it.
    public final class SilentPlaylists: PlaylistsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<[BridgePlaylistListRow]>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "PlaylistsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: PlaylistsSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> [BridgePlaylistListRow] {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
