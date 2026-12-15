import BaeKit
import Foundation

// The subscriptions the faked `AppHandle` in `AppServiceSubscriptionTests`
// hands out: each answers what its test delivers, or nothing.

/// Whether the cast picker lists nothing, which nothing answers: its one pull
/// answers that it was cancelled, which ends the screen's pulls.
final class NoCastPickerListsNothing: CastPickerListsNothingSubscription,
    @unchecked Sendable
{
    init() {
        super.init(noHandle: CastPickerListsNothingSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> Bool {
        throw BridgeError.Cancelled
    }

    override func cancel() async throws {}
}

/// A cast receiver list that lists nothing: its one pull answers that it was
/// cancelled, which ends the screen's pulls.
final class NoCastReceivers: CastReceiversSubscription, @unchecked Sendable {
    init() {
        super.init(noHandle: CastReceiversSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> [BridgeListedCastReceiver] {
        throw BridgeError.Cancelled
    }

    override func cancel() async throws {}
}

/// Values a test hands the app one at a time, each answering the app's next
/// pull, and failed reads in their place; cancelling answers a waiting pull
/// that it was cancelled.
final class PullQueue<Value: Sendable>: @unchecked Sendable {
    private let lock = NSLock()
    private var waiting: [Result<Value, any Error>] = []
    private var puller: CheckedContinuation<Value, any Error>?

    func deliver(_ value: Value) { answer(.success(value)) }

    /// The next pull answers that its read failed with `error`.
    func fail(_ error: any Error) { answer(.failure(error)) }

    private func answer(_ result: Result<Value, any Error>) {
        let puller = lock.withLock {
            let puller = self.puller
            self.puller = nil
            if puller == nil { waiting.append(result) }
            return puller
        }
        puller?.resume(with: result)
    }

    func next() async throws -> Value {
        try await withCheckedThrowingContinuation { continuation in
            let result = lock.withLock {
                if waiting.isEmpty {
                    puller = continuation
                    return Result<Value, any Error>?.none
                }
                return waiting.removeFirst()
            }
            if let result { continuation.resume(with: result) }
        }
    }

    func cancel() {
        let puller = lock.withLock {
            let puller = self.puller
            self.puller = nil
            return puller
        }
        puller?.resume(throwing: BridgeError.Cancelled)
    }
}

/// The sync status a test hands the app one value, or one failed read, at a
/// time.
final class FakeSyncStatus: SyncStatusSubscription, @unchecked Sendable {
    let values = PullQueue<BridgeSyncStatusSnapshot>()

    init() {
        super.init(noHandle: SyncStatusSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeSyncStatusSnapshot {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// What the activity indicator shows, a value a test hands the app at a time.
final class FakeSyncIndicator: SyncIndicatorSubscription, @unchecked Sendable {
    let values = PullQueue<BridgeSyncIndicator>()

    init() {
        super.init(noHandle: SyncIndicatorSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeSyncIndicator {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// The Uploading line, a value a test hands the app at a time.
final class FakeUploadingLine: UploadingLineSubscription, @unchecked Sendable {
    let values = PullQueue<BridgeUploadQueueActivity?>()

    init() {
        super.init(noHandle: UploadingLineSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeUploadQueueActivity? {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Whether sync is syncing, which never changes: a pull waits until it is cancelled.
final class SilentSyncing: SyncingSubscription, @unchecked Sendable {
    let values = PullQueue<BridgeSyncing>()

    init() {
        super.init(noHandle: SyncingSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeSyncing {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// The Pinning line, which never changes: a pull waits until it is cancelled.
final class SilentPinningLine: PinningLineSubscription, @unchecked Sendable {
    let values = PullQueue<BridgeDownloadQueueActivity?>()

    init() {
        super.init(noHandle: PinningLineSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeDownloadQueueActivity? {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// The Moving to this device line, which never changes: a pull waits until it is cancelled.
final class SilentMovingToThisDeviceLine: MovingToThisDeviceLineSubscription,
    @unchecked Sendable
{
    let values = PullQueue<BridgeDownloadQueueActivity?>()

    init() {
        super.init(noHandle: MovingToThisDeviceLineSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeDownloadQueueActivity? {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// This device's open invites, a list a test hands the app at a time.
final class FakeInvites: InvitesSubscription, @unchecked Sendable {
    let values = PullQueue<[BridgeInviteEntry]>()

    init() {
        super.init(noHandle: InvitesSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    private let cancelCount = Counter()
    var cancels: Int { cancelCount.count }

    override func next() async throws -> [BridgeInviteEntry] {
        try await values.next()
    }

    override func cancel() async throws {
        cancelCount.increment()
        values.cancel()
    }
}

/// One open invite or none, as a test hands it to the app.
final class FakeOpenInvite: OpenInviteSubscription, @unchecked Sendable {
    let values = PullQueue<BridgeInvite?>()

    init() {
        super.init(noHandle: OpenInviteSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeInvite? {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Preferences that never change after the ones the service was built with:
/// a pull waits until the caller cancels it.
final class SilentConfig: ConfigSubscription, @unchecked Sendable {
    private let values = PullQueue<BridgeConfig>()

    init() {
        super.init(noHandle: ConfigSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeConfig {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Saving settings that never change after the ones the service was built
/// with: a pull waits until the caller cancels it.
final class SilentSaving: SavingSubscription, @unchecked Sendable {
    private let values = PullQueue<BridgeSaving>()

    init() {
        super.init(noHandle: SavingSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeSaving {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Recorded storage that never changes after the one the service was built
/// with: a pull waits until the caller cancels it.
final class SilentRecordedStorage: RecordedStorageSubscription,
    @unchecked Sendable
{
    private let values = PullQueue<BridgeRecordedStorage>()

    init() {
        super.init(noHandle: RecordedStorageSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeRecordedStorage {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Playback values a test hands the app one at a time.
final class FakePlaybackValues: PlaybackValuesSubscription,
    @unchecked Sendable
{
    private let values = PullQueue<BridgePlaybackValues>()

    init() {
        super.init(noHandle: PlaybackValuesSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    func deliver(_ value: BridgePlaybackValues) { values.deliver(value) }

    override func next() async throws -> BridgePlaybackValues {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Timelines a test hands the app one at a time.
final class FakePlaybackTimeline: PlaybackTimelineSubscription,
    @unchecked Sendable
{
    private let timelines = PullQueue<BridgePlaybackTimeline>()

    init() {
        super.init(noHandle: PlaybackTimelineSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    func deliver(_ timeline: BridgePlaybackTimeline) {
        timelines.deliver(timeline)
    }

    override func next() async throws -> BridgePlaybackTimeline {
        try await timelines.next()
    }

    override func cancel() async throws { timelines.cancel() }
}

/// Queue statuses a test hands the app one at a time.
final class FakeQueueStatus: QueueStatusSubscription, @unchecked Sendable {
    private let values = PullQueue<BridgeQueueStatus>()

    init() {
        super.init(noHandle: QueueStatusSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    func deliver(_ value: BridgeQueueStatus) { values.deliver(value) }

    override func next() async throws -> BridgeQueueStatus {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Up Next lists a test hands the app one at a time.
final class FakeUpNext: UpNextSubscription, @unchecked Sendable {
    private let values = PullQueue<[BridgeQueueEntry]>()

    init() {
        super.init(noHandle: UpNextSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    func deliver(_ value: [BridgeQueueEntry]) { values.deliver(value) }

    override func next() async throws -> [BridgeQueueEntry] {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Preview states a test hands the app one at a time.
final class FakePreview: PreviewSubscription, @unchecked Sendable {
    private let values = PullQueue<BridgePreviewState>()

    init() {
        super.init(noHandle: PreviewSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    func deliver(_ value: BridgePreviewState) { values.deliver(value) }

    override func next() async throws -> BridgePreviewState {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// What the media controls show, a test hands the app one at a time.
final class FakeMediaControl: MediaControlSubscription, @unchecked Sendable {
    private let values = PullQueue<BridgeMediaControlPlayback>()

    init() {
        super.init(noHandle: MediaControlSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    func deliver(_ value: BridgeMediaControlPlayback) { values.deliver(value) }

    override func next() async throws -> BridgeMediaControlPlayback {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Whether uploads are paused, which never changes: a pull waits until it
/// is cancelled.
final class SilentUploadsPaused: UploadsPausedSubscription,
    @unchecked Sendable
{
    private let values = PullQueue<Bool>()

    init() {
        super.init(noHandle: UploadsPausedSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> Bool { try await values.next() }

    override func cancel() async throws { values.cancel() }
}

/// The download queue's counts, which never change: a pull waits until it is
/// cancelled.
final class SilentDownloadCounts: DownloadCountsSubscription,
    @unchecked Sendable
{
    private let values = PullQueue<BridgeDownloadCounts>()

    init() {
        super.init(noHandle: DownloadCountsSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeDownloadCounts {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// The library's name, which never changes: a pull waits until it is
/// cancelled.
final class SilentLibraryName: LibraryNameSubscription,
    @unchecked Sendable
{
    private let values = PullQueue<String>()

    init() {
        super.init(noHandle: LibraryNameSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> String { try await values.next() }

    override func cancel() async throws { values.cancel() }
}

/// The members, who never change: a pull waits until the caller cancels it.
final class SilentMembers: MembersSubscription, @unchecked Sendable {
    private let values = PullQueue<BridgeMembership>()

    init() {
        super.init(noHandle: MembersSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeMembership {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// The people, who never change: a pull waits until the caller cancels it.
final class SilentPeople: MembersViewSubscription, @unchecked Sendable {
    private let values = PullQueue<BridgeMembersView>()

    init() {
        super.init(noHandle: MembersViewSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeMembersView {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// Admin changes that never change: a pull waits until cancelled.
final class SilentAdminChanges: AdminChangesSubscription,
    @unchecked Sendable
{
    private let values = PullQueue<BridgeAdminChanges>()

    init() {
        super.init(noHandle: AdminChangesSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> BridgeAdminChanges {
        try await values.next()
    }

    override func cancel() async throws { values.cancel() }
}

/// A stream nothing feeds, which holds nothing: a pull waits until the
/// stream is cancelled, then answers that it was.
final class NoopFastValueStream: FastValueStream,
    @unchecked Sendable
{
    private let keys = PullQueue<[BridgeFastValueChange]>()

    init() {
        super.init(noHandle: FastValueStream.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> [BridgeFastValueChange] {
        try await keys.next()
    }

    override func cancel() {
        keys.cancel()
    }
}

/// A transfers stream nothing feeds, which holds nothing: a pull waits until the
/// stream is cancelled, then answers that it was.
final class NoopTransfersFastValueStream: TransfersFastValueStream,
    @unchecked Sendable
{
    private let keys = PullQueue<[BridgeTransfersFastValueChange]>()

    init() {
        super.init(noHandle: TransfersFastValueStream.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> [BridgeTransfersFastValueChange] {
        try await keys.next()
    }

    override func cancel() {
        keys.cancel()
    }
}

final class NoopTrackBufferedStream: TrackBufferedStream,
    @unchecked Sendable
{
    private let keys = PullQueue<[BridgeTrackBufferedChange]>()

    init() {
        super.init(noHandle: TrackBufferedStream.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func next() async throws -> [BridgeTrackBufferedChange] {
        try await keys.next()
    }

    override func cancel() {
        keys.cancel()
    }
}

/// The import area, which the app service reads its import list and live
/// queries from when it is built. The tests that build the service call
/// nothing else on it.
final class UntouchedImport: BridgeImport, @unchecked Sendable {
    init() {
        super.init(noHandle: BridgeImport.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func importList() -> ImportList {
        UntouchedImportList()
    }
}

/// The import tab's list, which the app service hands to the import
/// selection when it is built. The tests that build the service never act
/// on the selection, so no call reaches it.
final class UntouchedImportList: ImportList, @unchecked Sendable {
    init() {
        super.init(noHandle: ImportList.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }
}
