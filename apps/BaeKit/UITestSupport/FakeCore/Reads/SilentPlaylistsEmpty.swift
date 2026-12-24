#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Whether there is no playlist, which this read never answers: a pull
    /// waits until the caller cancels it.
    public final class SilentPlaylistsEmpty: PlaylistsEmptySubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>

        public init(line: OwedAnswers, arguments: ReadArguments) {
            values = PullQueue(
                line: line,
                name: "PlaylistsEmptySubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: PlaylistsEmptySubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> Bool {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
