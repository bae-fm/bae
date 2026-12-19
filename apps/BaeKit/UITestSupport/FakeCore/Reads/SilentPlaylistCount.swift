#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The number of playlists, which never change: a pull waits until the caller cancels it.
    public final class SilentPlaylistCount: PlaylistCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<UInt64>

        public init(line: OwedAnswers, arguments: ReadArguments) {
            values = PullQueue(
                line: line,
                name: "PlaylistCountSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: PlaylistCountSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> UInt64 {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
