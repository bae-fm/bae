#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A `BridgePlayback` that answers the playback reads the apps' `AppService`
    /// starts, and the queue's adds. A suspending call waits in the line for its
    /// turn.
    public final class FakePlayback: BridgePlayback, @unchecked Sendable {
        public let queueStatus: FakeQueueStatus
        public let upNext: FakeUpNext
        public let preview: FakePreview
        public let mediaControl: FakeMediaControl
        public let playbackValues: FakePlaybackValues
        public let timeline: FakePlaybackTimeline
        private let line: OwedAnswers

        public init(line: OwedAnswers) {
            self.line = line
            queueStatus = FakeQueueStatus(line: line)
            upNext = FakeUpNext(line: line)
            preview = FakePreview(line: line)
            mediaControl = FakeMediaControl(line: line)
            playbackValues = FakePlaybackValues(line: line)
            timeline = FakePlaybackTimeline(line: line)
            super.init(noHandle: BridgePlayback.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        /// The service tells core the device's time zone as it is built.
        public override func setLocalTimeZone(zone: BridgeLocalTimeZone) {
            line.record("setLocalTimeZone", "\(zone)")
        }

        public override func subscribePlaybackValues()
            -> PlaybackValuesSubscription
        {
            playbackValues.subscriptionMade()
            return playbackValues
        }

        /// The library holds every track but "missing", which an add leaves out.
        private func tracksAdded(_ trackIds: [String]) -> UInt32 {
            UInt32(trackIds.filter { $0 != "missing" }.count)
        }

        public override func addToQueue(trackIds: [String]) async throws
            -> UInt32
        {
            try await line.call("addToQueue", "\(trackIds)") {
                tracksAdded(trackIds)
            }
        }

        public override func addNext(trackIds: [String]) async throws -> UInt32
        {
            try await line.call("addNext", "\(trackIds)") {
                tracksAdded(trackIds)
            }
        }

        public override func insertInQueue(trackIds: [String], index: UInt32)
            async throws -> UInt32
        {
            try await line.call("insertInQueue", "\(trackIds), \(index)") {
                tracksAdded(trackIds)
            }
        }

        public override func playRelease(
            releaseId: String,
            startTrackId: String?,
            shuffle: Bool
        ) async throws -> BridgePlayOutcome {
            try await line.call(
                "playRelease",
                "\(releaseId), \(startTrackId ?? "none"), \(shuffle)"
            ) {
                .playing
            }
        }

        public override func addPickedToQueue(
            list: BridgeTrackList,
            trackIds: [String]
        ) async throws -> UInt32 {
            try await line.call("addPickedToQueue", "\(list), \(trackIds)") {
                UInt32(trackIds.count)
            }
        }

        public override func addPickedNext(
            list: BridgeTrackList,
            trackIds: [String]
        ) async throws -> UInt32 {
            try await line.call("addPickedNext", "\(list), \(trackIds)") {
                UInt32(trackIds.count)
            }
        }

        /// The window stops any preview when it appears.
        public override func previewStop() {
            line.record("previewStop")
        }

        public override func subscribePlaybackTimeline()
            -> PlaybackTimelineSubscription
        {
            timeline.subscriptionMade()
            return timeline
        }

        public override func feedTrackBuffered() -> TrackBufferedStream {
            NoopTrackBufferedStream(line: line)
        }

        public override func subscribeCastPickerListsNothing()
            -> CastPickerListsNothingSubscription
        {
            NoCastPickerListsNothing()
        }

        public override func subscribeCastReceivers()
            -> CastReceiversSubscription
        {
            NoCastReceivers()
        }

        public override func subscribeQueueStatus() -> QueueStatusSubscription {
            queueStatus.subscriptionMade()
            return queueStatus
        }

        public override func subscribeUpNext() -> UpNextSubscription {
            upNext.subscriptionMade()
            return upNext
        }

        public override func subscribePreview() -> PreviewSubscription {
            preview.subscriptionMade()
            return preview
        }

        public override func subscribeMediaControl() -> MediaControlSubscription
        {
            mediaControl.subscriptionMade()
            return mediaControl
        }
    }
#endif
