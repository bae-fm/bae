#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Playback values a test hands the app one at a time.
    public final class FakePlaybackValues: PlaybackValuesSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePlaybackValues>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "PlaybackValuesSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: PlaybackValuesSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public func deliver(_ value: BridgePlaybackValues) {
            values.deliver(value)
        }

        public func owe(_ value: BridgePlaybackValues) { values.owe(value) }

        public override func next() async throws -> BridgePlaybackValues {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
