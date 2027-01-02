#if DEBUG
    import BaeKit
    import BaeKitStore

    // One override for each call of the bridge's playback object that the
    // tests use.
    // swiftlint:disable type_body_length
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
        /// Why core refuses each reorder, once a test sets it.
        public var reorderRefusal: (any Error)?
        /// Why core refuses each removal from the queue, once a test sets it.
        public var removalRefusal: (any Error)?
        /// What a write of the volume throws, when a test sets it.
        public let volumeWriteFailure = Recorded<BridgeError?>(nil)
        /// What a write of the mute throws, when a test sets it.
        public let muteWriteFailure = Recorded<BridgeError?>(nil)
        /// What a write of the repeat mode throws, when a test sets it.
        public let repeatModeWriteFailure = Recorded<BridgeError?>(nil)
        /// What a play of the library, a release or releases answers in place
        /// of playing, when a test sets it.
        public let playOutcome = Recorded<BridgePlayOutcome?>(nil)
        private let upcomingList: FakeUpcomingList
        private let casting: FakeCastPlayback
        private let playAnswer: BridgePlaybackValues?
        /// What a command on picked tracks throws, when a test sets it.
        public let pickedFailure = Recorded<BridgeError?>(nil)

        init(
            line: OwedAnswers,
            playAnswer: BridgePlaybackValues?,
            onCastEnabled: @escaping @Sendable (Bool) -> Void,
            onCastTranscodeFormat:
                @escaping @Sendable (BridgeCastTranscodeFormat)
                -> Void
        ) {
            self.line = line
            self.playAnswer = playAnswer
            queueStatus = FakeQueueStatus(line: line)
            upNext = FakeUpNext(line: line)
            upcomingList = FakeUpcomingList(line: line)
            preview = FakePreview(line: line)
            mediaControl = FakeMediaControl(line: line)
            playbackValues = FakePlaybackValues(line: line)
            timeline = FakePlaybackTimeline(line: line)
            casting = FakeCastPlayback(
                line: line,
                playbackValues: playbackValues,
                onCastEnabled: onCastEnabled,
                onCastTranscodeFormat: onCastTranscodeFormat
            )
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
            casting.owePlaybackIfCasting()
            return playbackValues
        }

        public override func playLibraryShuffled() async throws
            -> BridgePlayOutcome
        {
            try await line.cancellableWrite(.playLibraryShuffled) {
                try play(call: "playLibraryShuffled")
            }
        }

        public override func playRelease(
            releaseId: String,
            startTrackId: String?,
            shuffle: Bool
        )
            async throws -> BridgePlayOutcome
        {
            try await line.cancellableWrite(
                .playRelease,
                "\(releaseId), \(String(describing: startTrackId)), \(shuffle)"
            ) {
                try play(call: "playRelease")
            }
        }

        public override func playReleases(releaseIds: [String]) async throws
            -> BridgePlayOutcome
        {
            try await line.cancellableWrite(.playReleases, "\(releaseIds)") {
                try play(call: "playReleases")
            }
        }

        public override func playPickedTracks(
            list: BridgeTrackList,
            trackIds: [String]
        ) async throws -> BridgePlayOutcome {
            try await picked(
                .playPickedTracks,
                list,
                trackIds,
                returning: .playing
            )
        }

        public override func addToQueue(trackIds: [String]) async throws
            -> UInt32
        {
            try await line.cancellableWrite(.addToQueue, "\(trackIds)") {
                tracksAdded(trackIds)
            }
        }

        public override func addNext(trackIds: [String]) async throws -> UInt32
        {
            try await line.cancellableWrite(.addNext, "\(trackIds)") {
                tracksAdded(trackIds)
            }
        }

        public override func insertInQueue(trackIds: [String], index: UInt32)
            async throws -> UInt32
        {
            try await line.cancellableWrite(
                .insertInQueue,
                "\(trackIds), \(index)"
            ) {
                tracksAdded(trackIds)
            }
        }

        public override func addPickedToQueue(
            list: BridgeTrackList,
            trackIds: [String]
        ) async throws -> UInt32 {
            try await queuePicked(.addPickedToQueue, list, trackIds)
        }

        public override func addPickedNext(
            list: BridgeTrackList,
            trackIds: [String]
        ) async throws -> UInt32 {
            try await queuePicked(.addPickedNext, list, trackIds)
        }

        public override func previewPlay(target: BridgePreviewTarget) throws {
            line.record(.previewPlay, "\(target)")
        }

        /// The window stops any preview when it appears.
        public override func previewStop() { line.record(.previewStop) }

        public override func previewSetPaused(paused: Bool) {
            line.record(.previewSetPaused, "\(paused)")
        }

        public override func previewSeekByRatio(ratio: Double) {
            line.record(.previewSeekByRatio, "\(ratio)")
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

        public override func pause() { line.record(.pause) }

        public override func resume() { line.record(.resume) }

        public override func cancelSidePauseCountdown() {
            line.record(.cancelSidePauseCountdown)
        }

        public override func nextTrack() { line.record(.nextTrack) }

        public override func previousTrack() { line.record(.previousTrack) }

        public override func seekByRatio(ratio: Double) {
            line.record(.seekByRatio, "\(ratio)")
        }

        public override func setVolumeLive(volume: Float) {
            line.record(.setVolumeLive, "\(volume)")
        }

        public override func cancelVolumeDrag() {
            line.record(.cancelVolumeDrag)
        }

        public override func setMuted(muted: Bool) async throws {
            try await line.cancellableWrite(.setMuted, "\(muted)") {
                if let failure = muteWriteFailure.value { throw failure }
            }
        }

        public override func setVolume(volume: Float) async throws {
            try await line.cancellableWrite(.setVolume, "\(volume)") {
                if let failure = volumeWriteFailure.value { throw failure }
            }
        }

        public override func setRepeatMode(mode: BridgeRepeatMode) async throws
        {
            try await line.cancellableWrite(.setRepeatMode, "\(mode)") {
                if let failure = repeatModeWriteFailure.value { throw failure }
            }
        }

        public override func setShuffle(on: Bool) async throws {
            try await line.cancellableWrite(.setShuffle, "\(on)") {}
        }

        // MARK: Queue

        public override func subscribeUpcomingView(
            shuffled: Bool,
            rows: BridgeRowsOnScreen
        ) -> UpcomingViewSubscription {
            upcomingList.view(shuffled: shuffled, rows: rows)
        }

        public override func subscribeUpcomingCount(shuffled: Bool)
            -> UpcomingCountSubscription
        {
            upcomingList.count(shuffled: shuffled)
        }

        public override func skipToEntry(entryId: String) async throws {
            try await line.cancellableWrite(.skipToEntry, entryId) {}
        }

        public override func removeEntry(entryId: String) async throws {
            try await line.cancellableWrite(.removeEntry, entryId) {
                if let removalRefusal { throw removalRefusal }
            }
        }

        public override func reorderEntry(
            entryId: String,
            gap: BridgeQueueGap
        ) async throws -> UInt64? {
            try await reorder(entryId, gap)
        }

        public override func clearUpNext() async throws {
            try await line.cancellableWrite(.clearUpNext) {}
        }

        public override func clearPlayingFrom() async throws {
            try await line.cancellableWrite(.clearPlayingFrom) {}
        }

        public override func startCastDiscovery(asker: BridgeBrowsingFor) {
            casting.startCastDiscovery(asker: asker)
        }

        public override func stopCastDiscovery(asker: BridgeBrowsingFor) {
            casting.stopCastDiscovery(asker: asker)
        }

        public override func stopCasting() {
            casting.stopCasting()
        }

        public override func setCastEnabled(enabled: Bool) async throws {
            try await casting.setCastEnabled(enabled: enabled)
        }

        public override func setCastTranscodeFormat(
            format: BridgeCastTranscodeFormat
        )
            async throws
        {
            try await casting.setCastTranscodeFormat(format: format)
        }

        public override func subscribeCastPickerListsNothing()
            -> CastPickerListsNothingSubscription
        {
            casting.subscribeCastPickerListsNothing()
        }

        public override func subscribeCastReceivers()
            -> CastReceiversSubscription
        {
            casting.subscribeCastReceivers()
        }

        /// Core clears the failure it published; a test gives the values that
        /// follow.
        public override func dismissPlaybackFailure() async throws {
            try await line.cancellableWrite(.dismissPlaybackFailure) {}
        }

        public override func castTo(
            deviceId: String,
            prompt: any AirPlayCodePromptCallback
        ) async throws {
            try await casting.castTo(deviceId: deviceId, prompt: prompt)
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
    // swiftlint:enable type_body_length

    /// The commands that the app sends the playback area. The area's fakes
    /// record a command only under one of these, so `commandNames` has each.
    enum PlaybackCommand: String, CaseIterable {
        case playLibraryShuffled
        case playRelease
        case playReleases
        case playPickedTracks
        case addToQueue
        case addNext
        case insertInQueue
        case addPickedToQueue
        case addPickedNext
        case previewPlay
        case previewStop
        case previewSetPaused
        case previewSeekByRatio
        case pause
        case resume
        case cancelSidePauseCountdown
        case nextTrack
        case previousTrack
        case seekByRatio
        case setVolumeLive
        case cancelVolumeDrag
        case setMuted
        case setVolume
        case setRepeatMode
        case setShuffle
        case skipToEntry
        case removeEntry
        case reorderEntry
        case clearUpNext
        case clearPlayingFrom
        case startCastDiscovery
        case stopCastDiscovery
        case stopCasting
        case setCastEnabled
        case setCastTranscodeFormat
        case castTo
        case dismissPlaybackFailure
    }

    extension OwedAnswers {
        func record(_ command: PlaybackCommand, _ arguments: String = "") {
            record(command.rawValue, arguments)
        }

        func cancellableWrite<Value: Sendable>(
            _ command: PlaybackCommand,
            _ arguments: String = "",
            change: @Sendable () throws -> Value
        ) async throws -> Value {
            try await cancellableWrite(
                command.rawValue,
                arguments,
                change: change
            )
        }
    }

    extension FakePlayback {
        /// The names under which this area records the commands that the app
        /// sends it. Its other records are reads and setup.
        public static let commandNames = Set(
            PlaybackCommand.allCases.map(\.rawValue)
        )

        public func owePlaybackValues(_ values: BridgePlaybackValues) {
            playbackValues.owe(values)
        }

        public func seedCastReceivers(_ receivers: [BridgeListedCastReceiver]?)
        {
            casting.seedReceivers(receivers)
        }

        public func findCastReceivers(_ receivers: [BridgeListedCastReceiver]) {
            casting.findReceivers(receivers)
        }

        /// The receiver `deviceId` asks for each of `requests`, in order,
        /// while a cast to it connects.
        public func seedAirPlayCodeRequests(
            _ requests: [BridgeAirPlayCodeRequest],
            of deviceId: String
        ) {
            casting.seedCodeRequests(requests, of: deviceId)
        }

        /// The owner of the receiver `deviceId` decides whether to accept a
        /// cast to it, which the cast says and then waits for.
        public func seedReceiverOwnerDecision(of deviceId: String) {
            casting.seedOwnerDecision(of: deviceId)
        }

        /// Every cast from now on fails with `error`.
        public func seedCastRefusal(_ error: BridgeError) {
            casting.seedRefusal(error)
        }

        /// The codes the person entered for the receivers' requests, in order.
        public var airPlayCodesEntered: [String] { casting.codesEntered.all }

        /// The tracks the queue plays from, after the one playing.
        public var upcoming: [BridgeQueueEntry] {
            get { upcomingList.rows }
            set { upcomingList.rows = newValue }
        }

        /// The play that filled what the queue plays from, which each view of
        /// the upcoming tracks answers with.
        public var upcomingPlay: Int64 {
            get { upcomingList.play }
            set { upcomingList.play = newValue }
        }

        /// The view and count subscriptions can answer in either order.
        public func oweUpcomingCount(_ count: Int) {
            upcomingList.oweCount(count)
        }

        public func oweUpcomingRows(_ rows: [BridgeQueueEntry]) {
            upcomingList.oweRows(rows)
        }

        public func oweUpcoming(_ rows: [BridgeQueueEntry]) {
            upcomingList.owe(rows)
        }

        /// The next pull of each view of the upcoming tracks answers the rows
        /// of `rows` at `window`, with the row the queue keeps on top
        /// `topRowMovedBy` places further down than before.
        public func oweUpcomingWindow(
            _ window: Range<Int>,
            of rows: [BridgeQueueEntry],
            topRowMovedBy: Int
        ) {
            upcomingList.oweWindow(
                window,
                of: rows,
                topRowMovedBy: topRowMovedBy
            )
        }

        /// The next pull of each view of the upcoming tracks answers that its
        /// read failed with `error`.
        public func failUpcomingRows(_ error: any Error) {
            upcomingList.failRows(error)
        }

        /// Answers a reorder, which core refuses once a test sets why.
        private func reorder(_ entryId: String, _ gap: BridgeQueueGap)
            async throws -> UInt64
        {
            try await line.cancellableWrite(.reorderEntry, "\(entryId), \(gap)")
            {
                if let reorderRefusal { throw reorderRefusal }
                return 0
            }
        }

        private func queuePicked(
            _ command: PlaybackCommand,
            _ list: BridgeTrackList,
            _ trackIds: [String]
        ) async throws -> UInt32 {
            try await picked(
                command,
                list,
                trackIds,
                returning: UInt32(trackIds.count)
            )
        }

        /// These bridge calls accept the picked IDs as a set.
        private func picked<Value: Sendable>(
            _ command: PlaybackCommand,
            _ list: BridgeTrackList,
            _ trackIds: [String],
            returning value: Value
        ) async throws -> Value {
            try await line.cancellableWrite(
                command,
                "\(list), \(trackIds.sorted())"
            ) {
                [pickedFailure] in
                if let error = pickedFailure.value { throw error }
                return value
            }
        }

        private func play(call: String) throws -> BridgePlayOutcome {
            if let outcome = playOutcome.value { return outcome }
            guard let playAnswer else {
                throw line.fail("The test gave no answer for \(call)")
            }
            playbackValues.owe(playAnswer)
            return .playing
        }

        /// The library holds every track but "missing", which an add leaves out.
        private func tracksAdded(_ trackIds: [String]) -> UInt32 {
            UInt32(trackIds.filter { $0 != "missing" }.count)
        }
    }
#endif
