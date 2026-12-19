#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The Pinning line the test hands to the Activity sheet.
    public final class FakePinningLine: PinningLineSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeDownloadQueueActivity?>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "PinningLineSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: PinningLineSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeDownloadQueueActivity?
        {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
