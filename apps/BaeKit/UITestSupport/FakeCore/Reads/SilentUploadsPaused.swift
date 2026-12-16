#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Whether uploads are paused, which never changes: a pull waits until it
    /// is cancelled.
    public final class SilentUploadsPaused: UploadsPausedSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>

        public init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "UploadsPausedSubscription")
            super.init(noHandle: UploadsPausedSubscription.NoHandle())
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
