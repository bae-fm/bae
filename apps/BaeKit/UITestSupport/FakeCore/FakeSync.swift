#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The sync calls of a `FakeAppHandle`, answering the reads the apps'
    /// `AppService` opens.
    public final class FakeSync: FakeLibraryKeeping, @unchecked Sendable {
        public let syncStatus: FakeSyncStatus
        public let syncIndicator: FakeSyncIndicator
        public let uploadingLine: FakeUploadingLine
        public let pinningLine: FakePinningLine
        public let movingToThisDeviceLine: FakeMovingToThisDeviceLine
        public let metadataLine: FakeDownloadingMetadataLine
        public let syncing: FakeSyncing
        /// What a write that changes the storage of a release runs, which the
        /// `FakeAppHandle` sets as it does for its transfer calls.
        public let storageChanged =
            Recorded<@Sendable (String) -> Void>({ _ in })
        /// What a reconnect fails with, when a test sets it.
        public let reconnectError = Recorded<BridgeError?>(nil)
        /// What a retry of the failed uploads fails with, when a test sets it.
        public let retryOutboxError = Recorded<BridgeError?>(nil)
        /// What a pause or resume of uploads fails with, when a test sets it.
        public let setSyncPausedError = Recorded<BridgeError?>(nil)
        /// The copy reset core decides: from the cloud and with nothing
        /// unsent, until a test sets another.
        public let copyResetDecision = Recorded(
            BridgeCopyReset(from: .cloud, notice: nil)
        )
        /// How core's wait for that decision ends without one, when a test
        /// sets it.
        public let copyResetError = Recorded<BridgeError?>(nil)
        private let uploadsPaused = Recorded<SilentUploadsPaused?>(nil)
        /// The stream of the Activity lines' bars that the app opened last.
        public let activityBars = Recorded<FakeFastValueStream?>(nil)
        /// The sync status that `deliverStatus` handed the app last.
        private let currentStatus = Recorded<BridgeSyncStatusSnapshot?>(nil)
        private let unmeteredState = Recorded<Bool>(false)
        private let unmeteredReads = CallLog<FakeUnmeteredOnly>()

        /// Whether pins wait for Wi-Fi, which a read of it owes first.
        public var unmeteredOnly: Bool {
            get { unmeteredState.value }
            set { unmeteredState.change { $0 = newValue } }
        }

        public override init(line: OwedAnswers) {
            syncStatus = FakeSyncStatus(line: line)
            syncIndicator = FakeSyncIndicator(line: line)
            uploadingLine = FakeUploadingLine(line: line)
            pinningLine = FakePinningLine(line: line)
            movingToThisDeviceLine = FakeMovingToThisDeviceLine(line: line)
            metadataLine = FakeDownloadingMetadataLine(line: line)
            syncing = FakeSyncing(line: line)
            line.hold(call: "copyReset")
            super.init(line: line)
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        /// What reading whether uploads are paused fails with, none for a
        /// read that answers.
        public let uploadsPausedError = Recorded<BridgeError?>(nil)

        /// Whether uploads are paused, which the session's open reads once.
        public override func getUploadsPaused() async throws -> Bool {
            try await line.cancellableRead("getUploadsPaused") {
                if let error = uploadsPausedError.value { throw error }
                return false
            }
        }

        /// Core decides a copy is behind at most once: the line holds the call
        /// until a test hands it on as that decision, or the app cancels it.
        public override func copyReset() async throws -> BridgeCopyReset {
            try await line.cancellableRead("copyReset") {
                [copyResetDecision, copyResetError] in
                if let error = copyResetError.value { throw error }
                return copyResetDecision.value
            }
        }

        public override func subscribeSyncStatus() -> SyncStatusSubscription {
            line.record("subscribeSyncStatus")
            syncStatus.subscriptionMade()
            return syncStatus
        }

        public override func subscribeSyncIndicator()
            -> SyncIndicatorSubscription
        {
            syncIndicator.subscriptionMade()
            return syncIndicator
        }

        public override func subscribeUnmeteredOnly()
            -> UnmeteredOnlySubscription
        {
            let read = FakeUnmeteredOnly(
                line: line,
                unmeteredOnly: unmeteredOnly
            )
            unmeteredReads.record(read)
            return read
        }

        public override func cancelReleaseTransition(releaseId: String)
            async throws
        {
            try await line.cancellableWrite(
                "cancelReleaseTransition",
                releaseId
            ) { [storageChanged] in
                storageChanged.value(releaseId)
            }
        }

        public override func setUnmeteredOnly(unmeteredOnly: Bool) async throws
        {
            try await line.cancellableWrite(
                "setUnmeteredOnly",
                "\(unmeteredOnly)"
            ) {
                self.unmeteredOnly = unmeteredOnly
                for read in unmeteredReads.all {
                    read.values.owe(unmeteredOnly)
                }
            }
        }

        public override func triggerSync() {
            line.record("triggerSync")
        }

        /// Hands the app `status`, which a later dismissal changes.
        func deliverStatus(_ status: BridgeSyncStatusSnapshot) {
            currentStatus.change { $0 = status }
            syncStatus.values.deliver(status)
        }

        /// Forgets the undone setup `operation` names, as core does, and owes
        /// the status without it.
        public override func dismissUndoneStorageSetup(operation: Int64)
            async throws
        {
            try await line.cancellableWrite(
                "dismissUndoneStorageSetup",
                "\(operation)"
            ) {
                guard var status = currentStatus.value,
                    status.undoneSetup?.operation == operation
                else { return }
                status.undoneSetup = nil
                currentStatus.change { $0 = status }
                syncStatus.values.owe(status)
            }
        }

        public override func retryNow() async throws -> BridgeSyncRetryOutcome {
            try await line.cancellableWrite("retryNow") { .synced }
        }

        public override func retryOutbox() async throws {
            try await line.cancellableWrite("retryOutbox") {
                if let error = retryOutboxError.value { throw error }
            }
        }

        public override func reconnectSync() async throws {
            try await line.cancellableWrite("reconnectSync") {
                if let error = reconnectError.value { throw error }
            }
        }

        public override func subscribeSyncing() -> SyncingSubscription {
            line.record("subscribeSyncing")
            syncing.values.made()
            return syncing
        }

        public override func subscribeUploadingLine()
            -> UploadingLineSubscription
        {
            uploadingLine.subscriptionMade()
            return uploadingLine
        }

        /// A new stream of the Activity lines' bars.
        func feedActivityBars() -> FastValueStream {
            let stream = FakeFastValueStream(line: line)
            activityBars.change { $0 = stream }
            return stream
        }

        public override func subscribePinningLine() -> PinningLineSubscription {
            line.record("subscribePinningLine")
            pinningLine.values.made()
            return pinningLine
        }

        public override func subscribeMovingToThisDeviceLine()
            -> MovingToThisDeviceLineSubscription
        {
            movingToThisDeviceLine.values.made()
            return movingToThisDeviceLine
        }

        public override func subscribeDownloadingMetadataLine()
            -> DownloadingMetadataLineSubscription
        {
            metadataLine.subscriptionMade()
            return metadataLine
        }

        public override func setSyncPaused(paused: Bool) async throws {
            try await line.cancellableWrite("setSyncPaused", "\(paused)") {
                if let error = setSyncPausedError.value { throw error }
                uploadsPaused.value?.values.owe(paused)
            }
        }

        /// Hands the app's read of the uploads' pause `paused`.
        func deliverUploadsPaused(_ paused: Bool) {
            guard let read = uploadsPaused.value else {
                preconditionFailure("the app reads no uploads pause")
            }
            read.values.deliver(paused)
        }

        public override func subscribeUploadsPaused()
            -> UploadsPausedSubscription
        {
            let read = SilentUploadsPaused(line: line)
            uploadsPaused.change { $0 = read }
            return read
        }
    }
#endif
