#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Timelines a test hands the app one at a time.
    public final class FakePlaybackTimeline: PlaybackTimelineSubscription,
        @unchecked Sendable
    {
        private let timelines: PullQueue<BridgePlaybackTimeline>

        public init(line: OwedAnswers) {
            timelines = PullQueue(
                line: line,
                name: "PlaybackTimelineSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: PlaybackTimelineSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { timelines.made() }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public func deliver(_ timeline: BridgePlaybackTimeline) {
            timelines.deliver(timeline)
        }

        public func owe(_ value: BridgePlaybackTimeline) {
            timelines.owe(value)
        }

        public override func next() async throws -> BridgePlaybackTimeline {
            try await timelines.next()
        }

        public override func cancel() async throws { timelines.cancel() }
    }
#endif
