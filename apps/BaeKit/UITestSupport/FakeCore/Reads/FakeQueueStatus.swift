#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Queue statuses a test hands the app one at a time.
    public final class FakeQueueStatus: QueueStatusSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeQueueStatus>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "QueueStatusSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: QueueStatusSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public func deliver(_ value: BridgeQueueStatus) {
            values.deliver(value)
        }

        public func owe(_ value: BridgeQueueStatus) { values.owe(value) }

        /// The next pull answers that the read failed with `error`.
        public func owe(failure error: any Error) { values.owe(failure: error) }

        public override func next() async throws -> BridgeQueueStatus {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
