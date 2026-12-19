#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Whether the person can make a playlist, which never change: a pull waits until the caller cancels it.
    public final class SilentCanCreatePlaylist: CanCreatePlaylistSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeCanCreatePlaylist>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "CanCreatePlaylistSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: CanCreatePlaylistSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeCanCreatePlaylist {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
