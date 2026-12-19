#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Playback values a test hands the app one at a time.
    public final class FakePlaybackValues: PlaybackValuesSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePlaybackValues>
        private let watchers = Recorded<
            [@Sendable (BridgePlaybackValues) -> Void]
        >([])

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
            tellWatchers(value)
        }

        public func owe(_ value: BridgePlaybackValues) {
            values.owe(value)
            tellWatchers(value)
        }

        /// Call `watcher` with each value the test gives the read, as the
        /// track-list reads that join playback's current track rerun.
        func watch(
            _ watcher: @escaping @Sendable (BridgePlaybackValues) -> Void
        ) {
            watchers.change { $0.append(watcher) }
        }

        private func tellWatchers(_ value: BridgePlaybackValues) {
            for watcher in watchers.value { watcher(value) }
        }

        public override func next() async throws -> BridgePlaybackValues {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
