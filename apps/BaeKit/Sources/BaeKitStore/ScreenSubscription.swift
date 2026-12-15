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
public final class ScreenSubscription<Source: PulledSubscription>: Sendable {
    private let source: Source
    private let pulls: Task<Void, Never>
    #if DEBUG
        private let ending = Ending()
    #endif

    /// Read `source`, which owes its first value: core answers its first
    /// pull at once.
    public convenience init(
        _ source: Source,
        onValue: @escaping @MainActor @Sendable (Source.Value) -> Void,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        self.init(
            source,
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
        onValue: @escaping @MainActor @Sendable (Source.Value) -> Void,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        self.init(
            source,
            owesFirstValue: false,
            onValue: onValue,
            onError: onError
        )
    }

    private init(
        _ source: Source,
        owesFirstValue: Bool,
        onValue: @escaping @MainActor @Sendable (Source.Value) -> Void,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        self.source = source
        #if DEBUG
            let firstValue = owesFirstValue ? ScreenReads.FirstValue() : nil
            let opening = HeldAnswers.opening()
            let ending = self.ending
        #endif
        pulls = Task { @MainActor in
            #if DEBUG
                defer { firstValue?.answered() }
            #endif
            while !Task.isCancelled {
                do {
                    let value = try await source.next()
                    #if DEBUG
                        // A test that counts an interaction takes each value
                        // in its own turn (`HeldAnswers`).
                        HeldAnswers.offer(opening: opening) {
                            firstValue?.answered()
                            if ending.isEnded { return }
                            onValue(value)
                        }
                    #else
                        if Task.isCancelled { return }
                        onValue(value)
                    #endif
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

    deinit {
        #if DEBUG
            ending.end()
        #endif
        pulls.cancel()
        let source = source
        Task { await Self.end(source) }
    }

    /// Stop pulling and end the subscription.
    public func stop() {
        #if DEBUG
            ending.end()
        #endif
        pulls.cancel()
        let source = source
        Task { await Self.end(source) }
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
    /// Whether a subscription has ended, for a value that waited for its turn
    /// (`HeldAnswers`) and finds the subscription gone.
    private final class Ending: Sendable {
        private let ended = OSAllocatedUnfairLock(initialState: false)

        var isEnded: Bool { ended.withLock { $0 } }

        func end() { ended.withLock { $0 = true } }
    }

    /// The screen reads of the process that have not yet answered: each
    /// `ScreenSubscription` that owes its first value counts from its start
    /// until that value, its first failure or its end, and each detail read
    /// that moves to another item counts until that item's value arrives, and
    /// each read a view schedules counts from the body that schedules it
    /// until its task starts, in `UnansweredCount.unanswered`.
    public enum ScreenReads {
        private static let waiting = UnansweredCount()

        /// One read's wait for its first answer, counted from its making
        /// until `answered`, which counts once, or until it goes.
        public final class FirstValue: Sendable {
            private let waits = OSAllocatedUnfairLock(initialState: true)

            public init() {
                ScreenReads.waiting.change(by: 1)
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
                ScreenReads.waiting.change(by: -1)
            }
        }
    }
#endif

/// A subscription's values as a screen takes them: each value a bridge
/// object answers with, turned into the shape the screen reads. Ending it
/// ends the bridge object.
public struct PulledValues<Value: Sendable>: PulledSubscription {
    private let pull: @Sendable () async throws -> Value
    private let end: @Sendable () async throws -> Void

    private init(
        pull: @escaping @Sendable () async throws -> Value,
        end: @escaping @Sendable () async throws -> Void
    ) {
        self.pull = pull
        self.end = end
    }

    /// Each value of `source`, turned by `transform`.
    public init<Source: PulledSubscription>(
        _ source: Source,
        _ transform: @escaping @Sendable (Source.Value) -> Value
    ) {
        self.init(
            pull: { transform(try await source.next()) },
            end: { try await source.cancel() }
        )
    }

    /// Each value of `source`, as it answers.
    public init<Source: PulledSubscription>(_ source: Source)
    where Source.Value == Value {
        self.init(source) { $0 }
    }

    public func next() async throws -> Value {
        try await pull()
    }

    public func cancel() async throws {
        try await end()
    }

    #if DEBUG
        /// Values `read` answers with, for shots and tests; `cancel` is
        /// what ending them does.
        public init(
            read: @escaping @Sendable () async throws -> Value,
            cancel: @escaping @Sendable () async throws -> Void = {}
        ) {
            self.init(pull: read, end: cancel)
        }
    #endif
}

// Every bridge object a screen pulls from, read only through
// `ScreenSubscription`. The fast values' stream conforms in
// `LatestValues.swift`, the one file that touches it.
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
extension PlaylistCountSubscription: PulledSubscription {}
extension CanCreatePlaylistSubscription: PulledSubscription {}
extension PlaylistHeadSubscription: PulledSubscription {}
extension PlaylistEntriesSubscription: PulledSubscription {}
extension LibraryNameSubscription: PulledSubscription {}
extension RatingSystemsSubscription: PulledSubscription {}
extension DeviceStorageSubscription: PulledSubscription {}
extension UnmeteredOnlySubscription: PulledSubscription {}
extension SetupStatesSubscription: PulledSubscription {}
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
extension ReleaseStorageBandSubscription: PulledSubscription {}
extension TrackCreditsSubscription: PulledSubscription {}
extension ReleaseGallerySubscription: PulledSubscription {}
extension PersonEditTextSubscription: PulledSubscription {}
extension PersonSourceMenusSubscription: PulledSubscription {}
extension PersonSourcePicturesSubscription: PulledSubscription {}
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
