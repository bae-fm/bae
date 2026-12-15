#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

/// Whether the cast picker lists nothing, which nothing answers: its one pull
/// answers that it was cancelled, which ends the screen's pulls.
public final class NoCastPickerListsNothing: CastPickerListsNothingSubscription,
    @unchecked Sendable
{
    public init() {
        super.init(noHandle: CastPickerListsNothingSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    public override func next() async throws -> Bool {
        throw BridgeError.Cancelled
    }

    public override func cancel() async throws {}
}

/// A cast receiver list that lists nothing: its one pull answers that it was
/// cancelled, which ends the screen's pulls.
public final class NoCastReceivers: CastReceiversSubscription, @unchecked Sendable {
    public init() {
        super.init(noHandle: CastReceiversSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    public override func next() async throws -> [BridgeListedCastReceiver] {
        throw BridgeError.Cancelled
    }

    public override func cancel() async throws {}
}

/// The sync status a test hands the app one value, or one failed read, at a
/// time.
public final class FakeSyncStatus: SyncStatusSubscription, @unchecked Sendable {
    public let values: PullQueue<BridgeSyncStatusSnapshot>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "SyncStatusSubscription", registered: false)
        super.init(noHandle: SyncStatusSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeSyncStatusSnapshot {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// What the activity indicator shows, a value a test hands the app at a time.
public final class FakeSyncIndicator: SyncIndicatorSubscription, @unchecked Sendable {
    public let values: PullQueue<BridgeSyncIndicator>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "SyncIndicatorSubscription", registered: false)
        super.init(noHandle: SyncIndicatorSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeSyncIndicator {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// The Uploading line, a value a test hands the app at a time.
public final class FakeUploadingLine: UploadingLineSubscription, @unchecked Sendable {
    public let values: PullQueue<BridgeUploadQueueActivity?>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "UploadingLineSubscription", registered: false)
        super.init(noHandle: UploadingLineSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeUploadQueueActivity? {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Whether sync is syncing, which never changes: a pull waits until it is cancelled.
public final class SilentSyncing: SyncingSubscription, @unchecked Sendable {
    public let values: PullQueue<BridgeSyncing>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "SyncingSubscription")
        super.init(noHandle: SyncingSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeSyncing {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// The Pinning line, which never changes: a pull waits until it is cancelled.
public final class SilentPinningLine: PinningLineSubscription, @unchecked Sendable {
    public let values: PullQueue<BridgeDownloadQueueActivity?>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "PinningLineSubscription")
        super.init(noHandle: PinningLineSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeDownloadQueueActivity? {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// The Moving to this device line, which never changes: a pull waits until it is cancelled.
public final class SilentMovingToThisDeviceLine: MovingToThisDeviceLineSubscription,
    @unchecked Sendable
{
    public let values: PullQueue<BridgeDownloadQueueActivity?>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "MovingToThisDeviceLineSubscription")
        super.init(noHandle: MovingToThisDeviceLineSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeDownloadQueueActivity? {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// This device's open invites, a list a test hands the app at a time.
public final class FakeInvites: InvitesSubscription, @unchecked Sendable {
    public let values: PullQueue<[BridgeInviteEntry]>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "InvitesSubscription", registered: false)
        super.init(noHandle: InvitesSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    private let cancelCount = Recorded(0)
    public var cancels: Int { cancelCount.value }

    public override func next() async throws -> [BridgeInviteEntry] {
        try await values.next()
    }

    public override func cancel() async throws {
        cancelCount.change { $0 += 1 }
        values.cancel()
    }
}

/// One open invite or none, as a test hands it to the app.
public final class FakeOpenInvite: OpenInviteSubscription, @unchecked Sendable {
    public let values: PullQueue<BridgeInvite?>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "OpenInviteSubscription")
        super.init(noHandle: OpenInviteSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeInvite? {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Preferences that never change after the ones the service was built with:
/// a pull waits until the caller cancels it.
public final class SilentConfig: ConfigSubscription, @unchecked Sendable {
    private let values: PullQueue<BridgeConfig>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "ConfigSubscription")
        super.init(noHandle: ConfigSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeConfig {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Saving settings that never change after the ones the service was built
/// with: a pull waits until the caller cancels it.
public final class SilentSaving: SavingSubscription, @unchecked Sendable {
    private let values: PullQueue<BridgeSaving>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "SavingSubscription")
        super.init(noHandle: SavingSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeSaving {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Recorded storage that never changes after the one the service was built
/// with: a pull waits until the caller cancels it.
public final class SilentRecordedStorage: RecordedStorageSubscription,
    @unchecked Sendable
{
    private let values: PullQueue<BridgeRecordedStorage>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "RecordedStorageSubscription")
        super.init(noHandle: RecordedStorageSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeRecordedStorage {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Playback values a test hands the app one at a time.
public final class FakePlaybackValues: PlaybackValuesSubscription,
    @unchecked Sendable
{
    private let values: PullQueue<BridgePlaybackValues>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "PlaybackValuesSubscription", registered: false)
        super.init(noHandle: PlaybackValuesSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public func deliver(_ value: BridgePlaybackValues) { values.deliver(value) }

    public override func next() async throws -> BridgePlaybackValues {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Timelines a test hands the app one at a time.
public final class FakePlaybackTimeline: PlaybackTimelineSubscription,
    @unchecked Sendable
{
    private let timelines: PullQueue<BridgePlaybackTimeline>

    public init(line: OwedAnswers) {
        timelines = PullQueue(line: line, name: "PlaybackTimelineSubscription", registered: false)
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

    public override func next() async throws -> BridgePlaybackTimeline {
        try await timelines.next()
    }

    public override func cancel() async throws { timelines.cancel() }
}

/// Queue statuses a test hands the app one at a time.
public final class FakeQueueStatus: QueueStatusSubscription, @unchecked Sendable {
    private let values: PullQueue<BridgeQueueStatus>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "QueueStatusSubscription", registered: false)
        super.init(noHandle: QueueStatusSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public func deliver(_ value: BridgeQueueStatus) { values.deliver(value) }

    public override func next() async throws -> BridgeQueueStatus {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Up Next lists a test hands the app one at a time.
public final class FakeUpNext: UpNextSubscription, @unchecked Sendable {
    private let values: PullQueue<[BridgeQueueEntry]>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "UpNextSubscription", registered: false)
        super.init(noHandle: UpNextSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public func deliver(_ value: [BridgeQueueEntry]) { values.deliver(value) }

    public override func next() async throws -> [BridgeQueueEntry] {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Preview states a test hands the app one at a time.
public final class FakePreview: PreviewSubscription, @unchecked Sendable {
    private let values: PullQueue<BridgePreviewState>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "PreviewSubscription", registered: false)
        super.init(noHandle: PreviewSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public func deliver(_ value: BridgePreviewState) { values.deliver(value) }

    public override func next() async throws -> BridgePreviewState {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// What the media controls show, a test hands the app one at a time.
public final class FakeMediaControl: MediaControlSubscription, @unchecked Sendable {
    private let values: PullQueue<BridgeMediaControlPlayback>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "MediaControlSubscription", registered: false)
        super.init(noHandle: MediaControlSubscription.NoHandle())
    }

    /// The app made this read: the line numbers it.
    public func subscriptionMade() { values.made() }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public func deliver(_ value: BridgeMediaControlPlayback) { values.deliver(value) }

    public override func next() async throws -> BridgeMediaControlPlayback {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Whether uploads are paused, which never changes: a pull waits until it
/// is cancelled.
public final class SilentUploadsPaused: UploadsPausedSubscription,
    @unchecked Sendable
{
    private let values: PullQueue<Bool>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "UploadsPausedSubscription")
        super.init(noHandle: UploadsPausedSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> Bool { try await values.next() }

    public override func cancel() async throws { values.cancel() }
}

/// The download queue's counts, which never change: a pull waits until it is
/// cancelled.
public final class SilentDownloadCounts: DownloadCountsSubscription,
    @unchecked Sendable
{
    private let values: PullQueue<BridgeDownloadCounts>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "DownloadCountsSubscription")
        super.init(noHandle: DownloadCountsSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeDownloadCounts {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// The library's name, which never changes: a pull waits until it is
/// cancelled.
public final class SilentLibraryName: LibraryNameSubscription,
    @unchecked Sendable
{
    private let values: PullQueue<String>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "LibraryNameSubscription")
        super.init(noHandle: LibraryNameSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> String { try await values.next() }

    public override func cancel() async throws { values.cancel() }
}

/// The members, who never change: a pull waits until the caller cancels it.
public final class SilentMembers: MembersSubscription, @unchecked Sendable {
    private let values: PullQueue<BridgeMembership>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "MembersSubscription")
        super.init(noHandle: MembersSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeMembership {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// The people, who never change: a pull waits until the caller cancels it.
public final class SilentPeople: MembersViewSubscription, @unchecked Sendable {
    private let values: PullQueue<BridgeMembersView>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "MembersViewSubscription")
        super.init(noHandle: MembersViewSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeMembersView {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// Admin changes that never change: a pull waits until cancelled.
public final class SilentAdminChanges: AdminChangesSubscription,
    @unchecked Sendable
{
    private let values: PullQueue<BridgeAdminChanges>

    public init(line: OwedAnswers) {
        values = PullQueue(line: line, name: "AdminChangesSubscription")
        super.init(noHandle: AdminChangesSubscription.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> BridgeAdminChanges {
        try await values.next()
    }

    public override func cancel() async throws { values.cancel() }
}

/// A stream nothing feeds, which holds nothing: a pull waits until the
/// stream is cancelled, then answers that it was.
public final class NoopFastValueStream: FastValueStream,
    @unchecked Sendable
{
    private let keys: PullQueue<[BridgeFastValueChange]>

    public init(line: OwedAnswers) {
        keys = PullQueue(line: line, name: "FastValueStream")
        super.init(noHandle: FastValueStream.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> [BridgeFastValueChange] {
        try await keys.next()
    }

    public override func cancel() {
        keys.cancel()
    }
}

/// A transfers stream nothing feeds, which holds nothing: a pull waits until the
/// stream is cancelled, then answers that it was.
public final class NoopTransfersFastValueStream: TransfersFastValueStream,
    @unchecked Sendable
{
    private let keys: PullQueue<[BridgeTransfersFastValueChange]>

    public init(line: OwedAnswers) {
        keys = PullQueue(line: line, name: "TransfersFastValueStream")
        super.init(noHandle: TransfersFastValueStream.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> [BridgeTransfersFastValueChange] {
        try await keys.next()
    }

    public override func cancel() {
        keys.cancel()
    }
}

public final class NoopTrackBufferedStream: TrackBufferedStream,
    @unchecked Sendable
{
    private let keys: PullQueue<[BridgeTrackBufferedChange]>

    public init(line: OwedAnswers) {
        keys = PullQueue(line: line, name: "TrackBufferedStream")
        super.init(noHandle: TrackBufferedStream.NoHandle())
    }

    public required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake core read is made by init(line:)")
    }

    public override func next() async throws -> [BridgeTrackBufferedChange] {
        try await keys.next()
    }

    public override func cancel() {
        keys.cancel()
    }
}
#endif
