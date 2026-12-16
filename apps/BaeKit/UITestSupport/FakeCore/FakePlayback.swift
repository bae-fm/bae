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
        /// The tracks the queue plays from, after the one playing.
        public var upcoming: [BridgeQueueEntry] = []
        private let upcomingViews = CallLog<FakeUpcomingView>()
        private let upcomingCounts = CallLog<FakeUpcomingCount>()
        private let receivers = Recorded<[BridgeListedCastReceiver]?>(nil)
        private let receiverReads = CallLog<FakeCastReceivers>()
        private let playAnswer: BridgePlaybackValues?

        public var castReceivers: [BridgeListedCastReceiver]? {
            get { receivers.value }
            set { receivers.change { $0 = newValue } }
        }

        public init(line: OwedAnswers, playAnswer: BridgePlaybackValues? = nil)
        {
            self.line = line
            self.playAnswer = playAnswer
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
            if let active = castReceivers?.first(where: \.isCasting) {
                oweCastPlayback(.on(device: active.receiver))
            }
            return playbackValues
        }

        public override func playLibraryShuffled() async throws
            -> BridgePlayOutcome
        {
            try await line.call("playLibraryShuffled") {
                play()
            }
        }

        public override func playRelease(
            releaseId: String,
            startTrackId: String?,
            shuffle: Bool
        )
            async throws -> BridgePlayOutcome
        {
            try await line.call(
                "playRelease",
                "\(releaseId), \(String(describing: startTrackId)), \(shuffle)"
            ) {
                guard playAnswer != nil else { return .playing }
                return play()
            }
        }

        private func play() -> BridgePlayOutcome {
            guard let playAnswer else {
                preconditionFailure("the test gave no playback values for Play")
            }
            playbackValues.owe(playAnswer)
            return .playing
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

        // MARK: Transport

        public override func pause() { line.record("pause") }

        public override func resume() { line.record("resume") }

        public override func nextTrack() { line.record("nextTrack") }

        public override func previousTrack() { line.record("previousTrack") }

        public override func seekByRatio(ratio: Double) {
            line.record("seekByRatio", "\(ratio)")
        }

        public override func setVolumeLive(volume: Float) {
            line.record("setVolumeLive", "\(volume)")
        }

        public override func setMuted(muted: Bool) {
            line.record("setMuted", "\(muted)")
        }

        public override func setVolume(volume: Float) async throws {
            try await line.call("setVolume", "\(volume)") {}
        }

        public override func setRepeatMode(mode: BridgeRepeatMode) async throws
        {
            try await line.call("setRepeatMode", "\(mode)") {}
        }

        public override func setShuffle(on: Bool) async throws {
            try await line.call("setShuffle", "\(on)") {}
        }

        // MARK: Queue

        public override func subscribeUpcomingView(
            shuffled: Bool,
            first: UInt64,
            last: UInt64
        ) -> UpcomingViewSubscription {
            let read = FakeUpcomingView(line: line, rows: upcoming)
            upcomingViews.record(read)
            return read
        }

        public override func subscribeUpcomingCount(shuffled: Bool)
            -> UpcomingCountSubscription
        {
            let read = FakeUpcomingCount(
                line: line,
                count: UInt64(upcoming.count)
            )
            upcomingCounts.record(read)
            return read
        }

        /// The queue now plays from `rows`: each read of the upcoming tracks
        /// answers them on its next pull.
        public func deliverUpcoming(_ rows: [BridgeQueueEntry]) {
            upcoming = rows
            for read in upcomingViews.all { read.deliver(rows: rows) }
            for read in upcomingCounts.all {
                read.deliver(count: UInt64(rows.count))
            }
        }

        public override func skipToEntry(entryId: String) async throws {
            try await line.call("skipToEntry", entryId) {}
        }

        public override func removeEntry(entryId: String) async throws {
            try await line.call("removeEntry", entryId) {}
        }

        public override func reorderEntry(
            entryId: String,
            lane: BridgeQueueLane,
            position: UInt64
        ) async throws -> Bool {
            try await line.call(
                "reorderEntry",
                "\(entryId), \(lane), \(position)"
            ) {
                true
            }
        }

        public override func clearUpNext() async throws {
            try await line.call("clearUpNext") {}
        }

        public override func clearPlayingFrom() async throws {
            try await line.call("clearPlayingFrom") {}
        }

        public override func startCastDiscovery(asker: BridgeBrowsingFor) {
            line.record("startCastDiscovery", "\(asker)")
        }

        public override func stopCastDiscovery(asker: BridgeBrowsingFor) {
            line.record("stopCastDiscovery", "\(asker)")
        }

        public override func stopCasting() {
            line.record("stopCasting")
            stopCurrentCast()
        }

        /// Called with the answer of a write that turns Play on other devices
        /// on or off, which changes the preferences.
        public var onCastEnabled: (@Sendable (Bool) -> Void)?
        var onCastTranscodeFormat: (@Sendable (BridgeCastTranscodeFormat) -> Void)?

        public override func setCastEnabled(enabled: Bool) async throws {
            try await line.call("setCastEnabled", "\(enabled)") {}
            onCastEnabled?(enabled)
            if !enabled { stopCurrentCast() }
        }

        public override func setCastTranscodeFormat(
            format: BridgeCastTranscodeFormat
        )
            async throws
        {
            try await line.call("setCastTranscodeFormat", "\(format)") {}
            onCastTranscodeFormat?(format)
        }

        public override func subscribeCastPickerListsNothing()
            -> CastPickerListsNothingSubscription
        {
            castReceivers == nil
                ? NoCastPickerListsNothing()
                : FakeCastListsNothing(
                    line: line,
                    listsNothing: castReceivers?.isEmpty == true
                )
        }

        public override func subscribeCastReceivers()
            -> CastReceiversSubscription
        {
            guard let listed = castReceivers else { return NoCastReceivers() }
            let read = FakeCastReceivers(line: line, receivers: listed)
            receiverReads.record(read)
            return read
        }

        public override func castTo(
            deviceId: String,
            prompt: any AirPlayCodePromptCallback
        ) async throws {
            try await line.call("castTo", deviceId) {
                try receivers.change { current in
                    guard var listed = current,
                        let index = listed.firstIndex(where: {
                            $0.receiver.id == deviceId
                        })
                    else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail: "no such Cast device"
                        )
                    }
                    for receiver in listed.indices {
                        listed[receiver].isCasting = receiver == index
                    }
                    current = listed
                    for read in receiverReads.all { read.owe(listed) }
                    oweCastPlayback(.on(device: listed[index].receiver))
                }
            }
        }

        private func stopCurrentCast() {
            receivers.change { current in
                guard var listed = current,
                    let index = listed.firstIndex(where: \.isCasting)
                else { return }
                listed[index].isCasting = false
                current = listed
                for read in receiverReads.all { read.owe(listed) }
                oweCastPlayback(.local)
            }
        }

        private func oweCastPlayback(_ destination: BridgeRemotePlayback) {
            playbackValues.owe(
                BridgePlaybackValues(
                    state: .stopped,
                    volume: 1,
                    isMuted: false,
                    remote: destination,
                    failure: nil
                )
            )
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
