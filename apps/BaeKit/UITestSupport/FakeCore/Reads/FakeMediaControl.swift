#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What the media controls show, a test hands the app one at a time.
    public final class FakeMediaControl: MediaControlSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeMediaControlPlayback>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "MediaControlSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: MediaControlSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public func deliver(_ value: BridgeMediaControlPlayback) {
            values.deliver(value)
        }

        public override func next() async throws -> BridgeMediaControlPlayback {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
