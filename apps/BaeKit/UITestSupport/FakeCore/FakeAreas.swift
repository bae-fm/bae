#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The transfers area of `FakeAppHandle`, whose reads and feeds hand over
    /// nothing.
    public final class FakeTransfers: BridgeTransfers, @unchecked Sendable {
        private let line: OwedAnswers

        public init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeTransfers.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        public override func feedDownloadTransfers() -> TransfersFastValueStream {
            NoopTransfersFastValueStream(line: line)
        }

        public override func subscribeDownloadCounts()
            -> DownloadCountsSubscription
        {
            SilentDownloadCounts(line: line)
        }

        public override func feedOutboxTransfers() -> BridgeOutboxFeeds {
            .streams(
                releases: NoopTransfersFastValueStream(line: line),
                total: NoopTransfersFastValueStream(line: line)
            )
        }
    }

    /// The sync calls of a `FakeAppHandle`, answering the reads the apps'
    /// `AppService` opens.
    public final class FakeSync: BridgeSync, @unchecked Sendable {
        public let syncStatus: FakeSyncStatus
        public let syncIndicator: FakeSyncIndicator
        public let uploadingLine: FakeUploadingLine
        private let line: OwedAnswers

        public init(line: OwedAnswers) {
            self.line = line
            syncStatus = FakeSyncStatus(line: line)
            syncIndicator = FakeSyncIndicator(line: line)
            uploadingLine = FakeUploadingLine(line: line)
            super.init(noHandle: BridgeSync.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        public override func subscribeSyncStatus() -> SyncStatusSubscription {
            syncStatus.subscriptionMade()
            return syncStatus
        }

        public override func subscribeSyncIndicator() -> SyncIndicatorSubscription {
            syncIndicator.subscriptionMade()
            return syncIndicator
        }

        public override func subscribeSyncing() -> SyncingSubscription {
            SilentSyncing(line: line)
        }

        public override func subscribeUploadingLine() -> UploadingLineSubscription {
            uploadingLine.subscriptionMade()
            return uploadingLine
        }

        public override func subscribePinningLine() -> PinningLineSubscription {
            SilentPinningLine(line: line)
        }

        public override func subscribeMovingToThisDeviceLine()
            -> MovingToThisDeviceLineSubscription
        {
            SilentMovingToThisDeviceLine(line: line)
        }

        public override func subscribeUploadsPaused() -> UploadsPausedSubscription {
            SilentUploadsPaused(line: line)
        }
    }

    /// The settings of `FakeAppHandle`: silent reads, and the membership and
    /// invite reads it records.
    public final class FakeSettings: BridgeSettings, @unchecked Sendable {
        private let line: OwedAnswers
        private let invites: FakeInvites
        private let subscribedNames = CallLog<String>()
        private let waitingReads =
            CallLog<(closed: [String], read: FakeOpenInvite)>()
        private let inviteReadList =
            CallLog<(inviteId: String, read: FakeOpenInvite)>()

        /// The membership and library-name reads opened so far, in order.
        public var subscribed: [String] { subscribedNames.all }
        /// How many times an invites read has been ended.
        public var invitesCancels: Int { invites.cancels }

        /// The reads of the waiting join request opened so far, each with the
        /// invites it leaves out, in order.
        public var waitingRequestReads: [(closed: [String], read: FakeOpenInvite)] {
            waitingReads.all
        }

        /// The reads of one invite opened so far, each with its invite id, in
        /// order.
        public var inviteReads: [(inviteId: String, read: FakeOpenInvite)] {
            inviteReadList.all
        }

        private func record(_ name: String) {
            subscribedNames.record(name)
        }

        public init(line: OwedAnswers) {
            self.line = line
            invites = FakeInvites(line: line)
            super.init(noHandle: BridgeSettings.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        public override func subscribeConfig() -> ConfigSubscription {
            SilentConfig(line: line)
        }

        public override func subscribeSaving() -> SavingSubscription {
            SilentSaving(line: line)
        }

        public override func subscribeRecordedStorage() -> RecordedStorageSubscription {
            SilentRecordedStorage(line: line)
        }

        public override func subscribeLibraryName() -> LibraryNameSubscription {
            record("libraryName")
            return SilentLibraryName(line: line)
        }

        public override func subscribeMembers() -> MembersSubscription {
            record("members")
            return SilentMembers(line: line)
        }

        public override func subscribeMembersView() -> MembersViewSubscription {
            record("membersView")
            return SilentPeople(line: line)
        }

        public override func subscribeInvites() -> InvitesSubscription {
            record("invites")
            invites.subscriptionMade()
            return invites
        }

        public override func subscribeAdminChanges(place: BridgeAdminChangePlace)
            throws -> AdminChangesSubscription
        {
            record("adminChanges \(place)")
            return SilentAdminChanges(line: line)
        }

        public override func subscribeInvite(invite: String) throws
            -> OpenInviteSubscription
        {
            let read = FakeOpenInvite(line: line)
            inviteReadList.record((invite, read))
            return read
        }

        public override func subscribeWaitingJoinRequest(closed: [String]) throws
            -> OpenInviteSubscription
        {
            let read = FakeOpenInvite(line: line)
            waitingReads.record((closed.sorted(), read))
            return read
        }

        public func deliverInvites(
            _ value: [BridgeInvite],
            refused: [BridgeRefusedInvite] = []
        ) {
            invites.values.deliver(
                value.map { .open(invite: $0) }
                    + refused.map { .refused(refused: $0) }
            )
        }
    }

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

        public override func subscribePlaybackValues() -> PlaybackValuesSubscription {
            playbackValues.subscriptionMade()
            return playbackValues
        }

        /// The library holds every track but "missing", which an add leaves out.
        private func tracksAdded(_ trackIds: [String]) -> UInt32 {
            UInt32(trackIds.filter { $0 != "missing" }.count)
        }

        public override func addToQueue(trackIds: [String]) async throws -> UInt32 {
            try await line.call("addToQueue", "\(trackIds)") {
                tracksAdded(trackIds)
            }
        }

        public override func addNext(trackIds: [String]) async throws -> UInt32 {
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

        public override func subscribeCastReceivers() -> CastReceiversSubscription {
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

        public override func subscribeMediaControl() -> MediaControlSubscription {
            mediaControl.subscriptionMade()
            return mediaControl
        }
    }

    /// The albums area, which answers the library list's window with the album
    /// rows its test gives, as core sends them, and then nothing.
    public final class FakeAlbums: BridgeAlbums, @unchecked Sendable {
        private let rows: [BridgeAlbumAppearance]

        public init(rows: [BridgeAlbumAppearance]) {
            self.rows = rows
            super.init(noHandle: BridgeAlbums.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(rows:)")
        }

        public override func subscribeListView(
            list: BridgeAlbumsList,
            first: UInt64,
            last: UInt64
        ) -> AlbumsListViewSubscription {
            FakeAlbumsListView(rows: rows)
        }
    }

    final class FakeAlbumsListView: AlbumsListViewSubscription, @unchecked Sendable
    {
        private let deliveries: FixedSubscription<BridgeAlbumsListView>

        init(rows: [BridgeAlbumAppearance]) {
            deliveries = FixedSubscription(
                value: BridgeAlbumsListView(start: 0, rows: .albums(rows: rows))
            )
            super.init(noHandle: AlbumsListViewSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(rows:)")
        }

        override func next() async throws -> BridgeAlbumsListView {
            try await deliveries.next()
        }

        override func cancel() async throws { try await deliveries.cancel() }
    }

    #if os(macOS)
        /// The import area, which the app service reads its import list and live
        /// queries from when it is built. The tests that build the service call
        /// nothing else on it.
        public final class UntouchedImport: BridgeImport, @unchecked Sendable {
            public init() {
                super.init(noHandle: BridgeImport.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                super.init(unsafeFromHandle: handle)
            }

            public override func importList() -> ImportList {
                UntouchedImportList()
            }
        }

        /// The import tab's list, which the app service hands to the import
        /// selection when it is built. The tests that build the service never act
        /// on the selection, so no call reaches it.
        public final class UntouchedImportList: ImportList, @unchecked Sendable {
            public init() {
                super.init(noHandle: ImportList.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                super.init(unsafeFromHandle: handle)
            }
        }
    #endif
#endif
