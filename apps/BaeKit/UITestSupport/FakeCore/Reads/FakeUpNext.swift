#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Up Next lists a test hands the app one at a time.
    public final class FakeUpNext: UpNextSubscription, @unchecked Sendable {
        private let values: PullQueue<[BridgeQueueEntry]>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "UpNextSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: UpNextSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public func deliver(_ value: [BridgeQueueEntry]) {
            values.deliver(value)
        }

        public func owe(_ value: [BridgeQueueEntry]) { values.owe(value) }

        public override func next() async throws -> [BridgeQueueEntry] {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
