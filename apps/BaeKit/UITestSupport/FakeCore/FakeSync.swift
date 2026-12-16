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

        public override func subscribeSyncIndicator()
            -> SyncIndicatorSubscription
        {
            syncIndicator.subscriptionMade()
            return syncIndicator
        }

        public override func subscribeSyncing() -> SyncingSubscription {
            SilentSyncing(line: line)
        }

        public override func subscribeUploadingLine()
            -> UploadingLineSubscription
        {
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

        public override func subscribeUploadsPaused()
            -> UploadsPausedSubscription
        {
            SilentUploadsPaused(line: line)
        }
    }
#endif
