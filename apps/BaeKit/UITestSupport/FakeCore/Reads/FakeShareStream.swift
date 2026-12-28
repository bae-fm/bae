#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The fake library's stream of shares, which reports the shares a test
    /// delivers to it.
    public final class FakeShareStream: ShareStream,
        @unchecked Sendable
    {
        private let keys: PullQueue<[ShareChange]>

        public init(line: OwedAnswers) {
            keys = PullQueue(
                line: line,
                name: "ShareStream",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            super.init(noHandle: ShareStream.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        /// Answers the pull that waits, or the next one, with `changes`.
        public func deliver(_ changes: [ShareChange]) {
            keys.deliver(changes)
        }

        public override func next() async throws -> [ShareChange] {
            try await keys.next()
        }

        public override func cancel() {
            keys.cancel()
        }
    }

    extension FakeShareStream {
        /// An image store's `feedPictureRead` for a shot of a wait whose
        /// share is known: each picture read it fills has got `share`.
        public static func pictureReads(
            at share: Double
        )
            -> @MainActor @Sendable (
                BridgeCoverImageSource,
                BridgePictureSlot,
                LatestStream<Double>,
                BugReports
            ) -> LatestFeed
        {
            { source, slot, stream, bugReporter in
                let handle = FakeAppHandle()
                let feed = stream.feedPictureRead(
                    of: source,
                    slot: slot,
                    from: handle,
                    bugReporter: bugReporter
                )
                handle.pictureReadShares.value[source]?
                    .deliver([ShareChange(key: Data(), value: share)])
                return feed
            }
        }
    }
#endif
