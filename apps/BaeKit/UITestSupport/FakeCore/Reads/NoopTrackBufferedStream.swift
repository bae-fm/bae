#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    public final class NoopTrackBufferedStream: TrackBufferedStream,
        @unchecked Sendable
    {
        private let keys: PullQueue<[BridgeTrackBufferedChange]>

        public init(line: OwedAnswers) {
            keys = PullQueue(
                line: line,
                name: "TrackBufferedStream",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            super.init(noHandle: TrackBufferedStream.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> [BridgeTrackBufferedChange]
        {
            try await keys.next()
        }

        public override func cancel() {
            keys.cancel()
        }
    }
#endif
