#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The sync calls of a `FakeAppHandle`, answering the reads the apps'
    /// `AppService` opens.
    public final class FakeSync: BridgeSync, @unchecked Sendable {
        public let syncStatus: FakeSyncStatus
        public let syncIndicator: FakeSyncIndicator
        public let uploadingLine: FakeUploadingLine
        public let pinningLine: FakePinningLine
        public let syncing: FakeSyncing
        /// What a reconnect fails with, when a test sets it.
        public let reconnectError = Recorded<BridgeError?>(nil)
        /// What a retry of the failed uploads fails with, when a test sets it.
        public let retryOutboxError = Recorded<BridgeError?>(nil)
        /// What a pause or resume of uploads fails with, when a test sets it.
        public let setSyncPausedError = Recorded<BridgeError?>(nil)
        /// The notice of the copy reset core decides, none when nothing was
        /// unsent.
        public let copyResetNotice = Recorded<BridgeCopyResetNotice?>(nil)
        /// How core's wait for that decision ends without one, when a test
        /// sets it.
        public let copyResetError = Recorded<BridgeError?>(nil)
        private let uploadsPaused = Recorded<SilentUploadsPaused?>(nil)
        private let line: OwedAnswers
        private let unmeteredState = Recorded<Bool>(false)
        private let unmeteredReads = CallLog<FakeUnmeteredOnly>()

        /// Whether pins wait for Wi-Fi, which a read of it owes first.
        public var unmeteredOnly: Bool {
            get { unmeteredState.value }
            set { unmeteredState.change { $0 = newValue } }
        }

        public init(line: OwedAnswers) {
            self.line = line
            syncStatus = FakeSyncStatus(line: line)
            syncIndicator = FakeSyncIndicator(line: line)
            uploadingLine = FakeUploadingLine(line: line)
            pinningLine = FakePinningLine(line: line)
            syncing = FakeSyncing(line: line)
            line.hold(call: "copyReset")
            super.init(noHandle: BridgeSync.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        /// What reading whether uploads are paused fails with, none for a
        /// read that answers.
        public let uploadsPausedError = Recorded<BridgeError?>(nil)

        /// Whether uploads are paused, which the session's open reads once.
        public override func getUploadsPaused() async throws -> Bool {
            try await line.read("getUploadsPaused") {
                if let error = uploadsPausedError.value { throw error }
                return false
            }
        }

        /// Core decides a copy is behind at most once: the line holds the call
        /// until a test hands it on as that decision, or the app cancels it.
        public override func copyReset() async throws -> BridgeCopyReset {
            try await line.cancellableCall("copyReset", isCommand: false) {
                [copyResetNotice, copyResetError] in
                if let error = copyResetError.value { throw error }
                return BridgeCopyReset(notice: copyResetNotice.value)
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
            try await line.write("cancelReleaseTransition", releaseId) {}
        }

        public override func setUnmeteredOnly(unmeteredOnly: Bool) async throws
        {
            try await line.write("setUnmeteredOnly", "\(unmeteredOnly)") {
                self.unmeteredOnly = unmeteredOnly
                for read in unmeteredReads.all {
                    read.values.owe(unmeteredOnly)
                }
            }
        }

        /// What replacing the S3 key answers.
        public var accessKeyOutcome: BridgeAccessKeyOutcome = .saved(
            replaced: nil
        )

        public override func useAccessKey(
            accessKeyId: String,
            secretAccessKey: String,
            cancellation: BridgeCancellation
        ) async throws -> BridgeAccessKeyOutcome {
            try await line.write(
                "useAccessKey",
                "\(accessKeyId), \(secretAccessKey)"
            ) {
                accessKeyOutcome
            }
        }

        public override func newStorageSetupRun() -> BridgeStorageSetupRun {
            FakeStorageSetupRun(line: line)
        }

        /// A storage setup on S3, which connects the bucket the form names.
        public override func saveSyncConfig(
            configData: BridgeSaveSyncConfig,
            setup: BridgeStorageSetupRun?
        ) async throws -> BridgeStorageSetup {
            try await line.write(
                "saveSyncConfig",
                "\(configData.bucket), \(configData.region), \(configData.accessKey)"
            ) {
                BridgeStorageSetup(
                    location: .s3(
                        bucket: configData.bucket,
                        region: configData.region,
                        endpoint: configData.endpoint,
                        profile: nil
                    ),
                    restoreCode: "SETU-PCOD-E001"
                )
            }
        }

        /// A sign-in that reconnects the recorded storage, which the app may
        /// cancel as it cancels core's.
        public override func signInAgain(setup: BridgeStorageSetupRun?)
            async throws -> BridgeStorageSetup
        {
            try await line.cancellableWrite("signInAgain") {
                BridgeStorageSetup(
                    location: .dropbox(
                        location: .appFolder,
                        accountLabel: nil,
                        folderLabel: nil
                    ),
                    restoreCode: "SETU-PCOD-E001"
                )
            }
        }

        /// The Dropbox shared folders the signed-in account has.
        public var sharedFolders: [BridgeStorageFolder] = []

        public override func dropboxSharedFolders() async throws
            -> [BridgeStorageFolder]
        {
            try await line.call("dropboxSharedFolders") { sharedFolders }
        }

        /// A setup that connects the location the person chose.
        public override func setupOauthStorage(
            location: BridgeStorageLocation,
            setup: BridgeStorageSetupRun?
        ) async throws -> BridgeStorageSetup {
            try await line.write("setupOauthStorage", "\(location)") {
                BridgeStorageSetup(
                    location: location,
                    restoreCode: "SETU-PCOD-E001"
                )
            }
        }

        public override func triggerSync() {
            line.record("triggerSync")
        }

        public override func retryNow() async throws -> BridgeSyncRetryOutcome {
            try await line.write("retryNow") { .synced }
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

        public override func subscribePinningLine() -> PinningLineSubscription {
            line.record("subscribePinningLine")
            pinningLine.values.made()
            return pinningLine
        }

        public override func subscribeMovingToThisDeviceLine()
            -> MovingToThisDeviceLineSubscription
        {
            SilentMovingToThisDeviceLine(line: line)
        }

        public override func setSyncPaused(paused: Bool) async throws {
            try await line.write("setSyncPaused", "\(paused)") {
                if let error = setSyncPausedError.value { throw error }
                uploadsPaused.value?.values.owe(paused)
            }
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
