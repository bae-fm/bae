import BaeKit
import Foundation
import os

private let logger = Logger.bae("ScreenSubscription")

/// A bridge object a screen pulls its values from: each `next()` answers
/// with the next value core delivers, and `cancel()` ends it.
public protocol PulledSubscription: Sendable {
    associatedtype Value: Sendable
    func next() async throws -> Value
    func cancel() async throws
}

/// The one way a screen reads a subscription: pull each value and hand it to
/// the screen on the main actor, until `stop()` or until the subscription
/// ends, which it does when a pull answers cancelled or answers that the
/// runtime is shutting down: neither clears, and a reader that pulled on
/// would spin on the answer until the process ended. A failed read is handed
/// to `onError` and the pulls go on: the next value answers the next read that
/// succeeds. Once stopped, nothing more is handed on, even a value whose pull
/// was already under way.
///
/// A fake supplies its own `unanswered` counter, which counts the first value
/// and the call that ends the subscription.
public final class ScreenSubscription<Source: PulledSubscription>: Sendable {
    private let source: Source
    /// Where the call that ends the subscription counts.
    private let unanswered: UnansweredCount?
    private let pulls: Task<Void, Never>

    /// Read `source`, which owes its first value: core answers its first
    /// pull at once.
    public convenience init(
        _ source: Source,
        unanswered: UnansweredCount?,
        onValue: @escaping @MainActor @Sendable (Source.Value) -> Void,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        self.init(
            source,
            unanswered: unanswered,
            owesFirstValue: true,
            onValue: onValue,
            onError: onError
        )
    }

    /// Read `source`, which answers only when its value changes, so it
    /// owes no value now: a stream of fast values, which holds nothing
    /// until something moves, or a setup's states, which answer once the
    /// setup reports a step.
    public convenience init(
        changesOf source: Source,
        unanswered: UnansweredCount?,
        onValue: @escaping @MainActor @Sendable (Source.Value) -> Void,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        self.init(
            source,
            unanswered: unanswered,
            owesFirstValue: false,
            onValue: onValue,
            onError: onError
        )
    }

    private init(
        _ source: Source,
        unanswered: UnansweredCount?,
        owesFirstValue: Bool,
        onValue: @escaping @MainActor @Sendable (Source.Value) -> Void,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        self.source = source
        self.unanswered = unanswered
        #if DEBUG
            let firstValue =
                owesFirstValue
                ? ScreenReads.FirstValue(count: unanswered ?? .screenReads)
                : nil
        #endif
        pulls = UnansweredCommand.apart {
            Task { @MainActor in
                #if DEBUG
                    defer { firstValue?.answered() }
                #endif
                while !Task.isCancelled {
                    do {
                        let value = try await source.next()
                        #if DEBUG
                            firstValue?.answered()
                        #endif
                        if Task.isCancelled { return }
                        onValue(value)
                    }
                    catch BridgeError.Cancelled {
                        return
                    }
                    catch BridgeError.ShuttingDown {
                        return
                    }
                    catch is CancellationError {
                        return
                    }
                    catch {
                        #if DEBUG
                            firstValue?.answered()
                        #endif
                        if Task.isCancelled { return }
                        onError(error)
                    }
                }
            }
        }
    }

    /// Read `source`, which owes its first value, with the counter that
    /// `source` carries.
    public convenience init<Value: Sendable>(
        _ source: PulledValues<Value>,
        onValue: @escaping @MainActor @Sendable (Value) -> Void,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) where Source == PulledValues<Value> {
        self.init(
            source,
            unanswered: source.unanswered,
            onValue: onValue,
            onError: onError
        )
    }

    deinit {
        pulls.cancel()
        let source = source
        UnansweredCommand.task(counting: unanswered) {
            await Self.end(source)
        }
    }

    /// Stop pulling and end the subscription.
    public func stop() {
        pulls.cancel()
        let source = source
        UnansweredCommand.task(counting: unanswered) {
            await Self.end(source)
        }
    }

    private static func end(_ source: Source) async {
        do {
            try await source.cancel()
        }
        catch {
            logger.warning(
                "a screen subscription did not end cleanly: \(String(reflecting: error))"
            )
        }
    }
}

#if DEBUG
    extension UnansweredCount {
        /// The counter used by screen reads outside a fake library.
        public static let screenReads = UnansweredCount()
    }

    /// The screen reads of the process that have not yet answered: each
    /// `ScreenSubscription` that owes its first value counts from its start
    /// until that value, its first failure or its end, and each detail read
    /// that moves to another item counts until that item's value arrives,
    /// in `UnansweredCount.unanswered`. A detail read that moves before its
    /// first answer counts once: through its subscription until that answer,
    /// and then, if that answer is a value for an item it left, until the
    /// value of the item it is on arrives.
    public enum ScreenReads {
        /// One read's wait for its first answer, counted from its making
        /// until `answered`, which counts once, or until it goes.
        public final class FirstValue: Sendable {
            private let waits = OSAllocatedUnfairLock(initialState: true)
            private let count: UnansweredCount

            public init(count: UnansweredCount) {
                self.count = count
                count.change(by: 1)
            }

            deinit {
                answered()
            }

            public func answered() {
                let waited = waits.withLock { waits in
                    defer { waits = false }
                    return waits
                }
                guard waited else { return }
                count.change(by: -1)
            }
        }
    }
#endif

/// A subscription's values as a screen takes them: each value a bridge
/// object answers with, turned into the shape the screen reads. Ending it
/// ends the bridge object. The reader passes the fake's counter, when it
/// has one, on to its `ScreenSubscription`.
public struct PulledValues<Value: Sendable>: PulledSubscription {
    private let pull: @Sendable () async throws -> Value
    private let end: @Sendable () async throws -> Void
    public let unanswered: UnansweredCount?

    private init(
        unanswered: UnansweredCount?,
        pull: @escaping @Sendable () async throws -> Value,
        end: @escaping @Sendable () async throws -> Void
    ) {
        self.unanswered = unanswered
        self.pull = pull
        self.end = end
    }

    /// Each value of `source`, a bridge object, turned by `transform`, whose
    /// error is the read's failure.
    public init<Source: PulledSubscription>(
        _ source: Source,
        unanswered: UnansweredCount?,
        _ transform: @escaping @Sendable (Source.Value) throws -> Value
    ) {
        self.init(
            unanswered: unanswered,
            pull: { try transform(try await source.next()) },
            end: { try await source.cancel() }
        )
    }

    /// Each value of `source`, a bridge object, as it answers.
    public init<Source: PulledSubscription>(
        _ source: Source,
        unanswered: UnansweredCount?
    )
    where Source.Value == Value {
        self.init(source, unanswered: unanswered) { $0 }
    }

    /// Each value of `source`, turned by `transform`, with the counter of
    /// `source`.
    public init<Other>(
        _ source: PulledValues<Other>,
        _ transform: @escaping @Sendable (Other) -> Value
    ) {
        self.init(source, unanswered: source.unanswered, transform)
    }

    public func next() async throws -> Value {
        try await pull()
    }

    public func cancel() async throws {
        try await end()
    }

    #if DEBUG
        /// Values `read` answers with, for shots and tests of a view that
        /// reads no library; `cancel` is what ending them does.
        public init(
            read: @escaping @Sendable () async throws -> Value,
            cancel: @escaping @Sendable () async throws -> Void = {}
        ) {
            self.init(unanswered: nil, pull: read, end: cancel)
        }
    #endif
}

// Every bridge object a screen pulls from, read only through
// `ScreenSubscription`. The fast values' streams conform in
// `LatestValues.swift`.
extension LocalNetworkRefusedSubscription: PulledSubscription {}
extension PlaybackValuesSubscription: PulledSubscription {}
extension PlaybackTimelineSubscription: PulledSubscription {}
extension CastReceiversSubscription: PulledSubscription {}
extension CastPickerListsNothingSubscription: PulledSubscription {}
extension ConfigSubscription: PulledSubscription {}
extension SavingSubscription: PulledSubscription {}
extension RecordedStorageSubscription: PulledSubscription {}
extension SavePresetSubscription: PulledSubscription {}
extension SaveChoiceSubscription: PulledSubscription {}
extension QueueStatusSubscription: PulledSubscription {}
extension UpNextSubscription: PulledSubscription {}
extension PreviewSubscription: PulledSubscription {}
extension MediaControlSubscription: PulledSubscription {}
extension UpcomingViewSubscription: PulledSubscription {}
extension UpcomingCountSubscription: PulledSubscription {}
extension DownloadCountsSubscription: PulledSubscription {}
extension UploadsPausedSubscription: PulledSubscription {}
extension SyncStatusSubscription: PulledSubscription {}
extension SyncIndicatorSubscription: PulledSubscription {}
extension SyncingSubscription: PulledSubscription {}
extension UploadingLineSubscription: PulledSubscription {}
extension DownloadingMetadataLineSubscription: PulledSubscription {}
extension PinningLineSubscription: PulledSubscription {}
extension MovingToThisDeviceLineSubscription: PulledSubscription {}
extension MembersSubscription: PulledSubscription {}
extension InvitesSubscription: PulledSubscription {}
extension AdminChangesSubscription: PulledSubscription {}
extension AddDeviceStatusSubscription: PulledSubscription {}
extension MembersViewSubscription: PulledSubscription {}
extension MemberSubscription: PulledSubscription {}
extension OpenInviteSubscription: PulledSubscription {}
extension PlaylistsSubscription: PulledSubscription {}
extension PlaylistAddTargetsSubscription: PulledSubscription {}
extension PlaylistsEmptySubscription: PulledSubscription {}
extension CanCreatePlaylistSubscription: PulledSubscription {}
extension PlaylistHeadSubscription: PulledSubscription {}
extension PlaylistEntriesSubscription: PulledSubscription {}
extension LibraryNameSubscription: PulledSubscription {}
extension RatingSystemsSubscription: PulledSubscription {}
extension DeviceStorageSubscription: PulledSubscription {}
extension UnmeteredOnlySubscription: PulledSubscription {}
extension SetupStatesSubscription: PulledSubscription {}
extension StartWorkSubscription: PulledSubscription {}
extension StorageSetupFinishingSubscription: PulledSubscription {}
extension ListViewSubscription: PulledSubscription {}
extension ListCountSubscription: PulledSubscription {}
extension ListPageSubscription: PulledSubscription {}
extension PeopleListViewSubscription: PulledSubscription {}
extension PeopleListCountSubscription: PulledSubscription {}
extension AlbumsListViewSubscription: PulledSubscription {}
extension AlbumsListCountSubscription: PulledSubscription {}
extension TransfersListViewSubscription: PulledSubscription {}
extension TransfersListCountSubscription: PulledSubscription {}
extension AlbumSectionsSubscription: PulledSubscription {}
extension AlbumPlaceSubscription: PulledSubscription {}
extension AlbumSelectionSubscription: PulledSubscription {}
extension LibrarySearchSubscription: PulledSubscription {}
extension AlbumHeadSubscription: PulledSubscription {}
extension AlbumReleaseChoicesSubscription: PulledSubscription {}
extension AlbumReleaseSubscription: PulledSubscription {}
extension AlbumTrackListSubscription: PulledSubscription {}
extension ReleaseDetailsSubscription: PulledSubscription {}
extension LackedAlbumSubscription: PulledSubscription {}
extension LackedAlbumTitleSubscription: PulledSubscription {}
extension LackedWorkSubscription: PulledSubscription {}
extension LackedWorkTitleSubscription: PulledSubscription {}
extension ReleaseStorageBandSubscription: PulledSubscription {}
extension TrackCreditsSubscription: PulledSubscription {}
extension ReleaseGallerySubscription: PulledSubscription {}
extension PersonEditTextSubscription: PulledSubscription {}
extension PersonSourceMenusSubscription: PulledSubscription {}
extension PersonSourcePicturesSubscription: PulledSubscription {}
extension PersonGallerySubscription: PulledSubscription {}
extension PersonPicturesSubscription: PulledSubscription {}
extension PersonPictureSubscription: PulledSubscription {}
extension SourcePictureKeptSubscription: PulledSubscription {}
extension CatalogArtistSearchSubscription: PulledSubscription {}
extension CatalogPeopleSubscription: PulledSubscription {}
extension MergePreviewSubscription: PulledSubscription {}
extension StorageSelectionSubscription: PulledSubscription {}
extension StorageUploadQueueSubscription: PulledSubscription {}
extension StorageDownloadQueueSubscription: PulledSubscription {}
extension StorageOutputQueueSubscription: PulledSubscription {}
#if os(macOS)
    extension ImportCountsSubscription: PulledSubscription {}
    extension CandidateCardsSubscription: PulledSubscription {}
    extension CandidateSearchHeadSubscription: PulledSubscription {}
    extension CandidateSearchSourcesSubscription: PulledSubscription {}
    extension CandidateSearchCardsSubscription: PulledSubscription {}
    extension CandidateRuntimeSubscription: PulledSubscription {}
    extension CatalogApplyStepSubscription: PulledSubscription {}
    extension ReleaseEditHeadSubscription: PulledSubscription {}
    extension ReleaseEditAlbumArtistsSubscription: PulledSubscription {}
    extension ReleaseEditTracksSubscription: PulledSubscription {}
    extension ReleaseEditFilesSubscription: PulledSubscription {}
    extension ReleaseEditImagesSubscription: PulledSubscription {}
    extension ReleaseEditFiledAlbumSubscription: PulledSubscription {}
    extension ReleaseEditFilesToReadSubscription: PulledSubscription {}
    extension FolderScansSubscription: PulledSubscription {}
    extension ScanningFoldersSubscription: PulledSubscription {}
    extension SubsonicSubscription: PulledSubscription {}
    extension KeptLibrarySubscription: PulledSubscription {}
    extension McpServerStatusSubscription: PulledSubscription {}
    extension StorageInspectorSubscription: PulledSubscription {}
    extension StorageFileSubscription: PulledSubscription {}
    extension ImportCandidateHeadSubscription: PulledSubscription {}
    extension ImportCandidateSummarySubscription: PulledSubscription {}
    extension ImportCandidateAlbumArtistsSubscription: PulledSubscription {}
    extension ImportCandidateTracksSubscription: PulledSubscription {}
    extension ImportCandidateFilesSubscription: PulledSubscription {}
    extension ImportCandidateImagesSubscription: PulledSubscription {}
    extension ImportCandidateFiledAlbumSubscription: PulledSubscription {}
    extension ImportCandidateLeftOutSubscription: PulledSubscription {}
    extension SheetLineChoicesSubscription: PulledSubscription {}
    extension InvalidCandidateHeadSubscription: PulledSubscription {}
    extension InvalidCandidateImagesSubscription: PulledSubscription {}
    extension InvalidCandidateFilesSubscription: PulledSubscription {}
    extension ReleaseFilesSubscription: PulledSubscription {}
    extension CoverGallerySubscription: PulledSubscription {}
    extension FolderImagesSubscription: PulledSubscription {}

    extension ImportListViewSubscription: PulledSubscription {}
    extension ImportListCountSubscription: PulledSubscription {}
    extension ImportSummarySubscription: PulledSubscription {}
    extension ImportFilterEntriesSubscription: PulledSubscription {}
    extension ImportSelectionSubscription: PulledSubscription {}
#endif
