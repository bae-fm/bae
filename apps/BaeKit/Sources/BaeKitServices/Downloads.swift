import BaeKit
import Foundation

/// Controls for the download (pin) queue: enqueue releases to pin,
/// pause/resume the queue, retry failed downloads, and cancel downloads.
/// Mirrors the outbox controls on `Sync`, wrapping the corresponding
/// `handle.*` methods. The queue itself lives in the core; the Storage
/// Manager's inspector reads a release's entry in it, and `DownloadStore`
/// holds the bytes each download has moved.
public final class Downloads: Sendable, Observable {
    /// Enqueue releases to pin locally. They join the serial download
    /// queue; the worker drains them one at a time. The queue arrives through
    /// its live read, and the bytes each download moves through its transfers.
    public let queuePins:
        @Sendable (_ releaseIds: [String]) async throws -> Void
    /// Unpin releases, all in one write: their files leave this device at
    /// once; each release stays in the cloud and plays from there.
    public let unpinReleases:
        @Sendable (_ releaseIds: [String]) async throws -> Void
    /// Pause or resume the download queue. Pausing stops the running download
    /// at once and leaves it queued; resuming continues a pin from the bytes
    /// it kept, and starts a move to this device again from its start.
    public let setDownloadsPaused:
        @Sendable (_ paused: Bool) async throws -> Void
    /// Cancel a release's download — drops a queued/failed entry or aborts the
    /// in-flight one (the release stays cloud-only).
    public let cancelDownload:
        @Sendable (_ releaseId: String) async throws -> Void
    /// Queue one release's failed download again; other failed downloads stay
    /// failed.
    public let retryDownload:
        @Sendable (_ releaseId: String) async throws -> Void
    /// Whether Unpin asks first. A persisted device-local setting: the Unpin
    /// alert's "Don't show this again" turns it off, Settings turns it back on.
    public let setAskBeforeUnpinning:
        @Sendable (_ enabled: Bool) async throws -> Void
    /// How many downloads a pin fetches at once (1...8). A persisted device-local
    /// config write, unlike the runtime pause/cancel controls: it throws on an
    /// out-of-range value or a failed write, so the picker can snap back. Takes
    /// effect the next time the library's coven handle opens.
    public let setMaxConcurrentDownloads:
        @Sendable (_ n: UInt32) async throws -> Void

    public init(
        queuePins: @escaping @Sendable ([String]) async throws -> Void = { _ in
        },
        unpinReleases: @escaping @Sendable ([String]) async throws -> Void = {
            _ in
        },
        setDownloadsPaused: @escaping @Sendable (Bool) async throws -> Void = {
            _ in
        },
        cancelDownload: @escaping @Sendable (String) async throws -> Void = {
            _ in
        },
        retryDownload: @escaping @Sendable (String) async throws -> Void = {
            _ in
        },
        setAskBeforeUnpinning:
            @escaping @Sendable (Bool) async throws -> Void = { _ in },
        setMaxConcurrentDownloads:
            @escaping @Sendable (UInt32) async throws -> Void =
            {
                _ in
            }
    ) {
        self.queuePins = queuePins
        self.unpinReleases = unpinReleases
        self.setDownloadsPaused = setDownloadsPaused
        self.cancelDownload = cancelDownload
        self.retryDownload = retryDownload
        self.setAskBeforeUnpinning = setAskBeforeUnpinning
        self.setMaxConcurrentDownloads = setMaxConcurrentDownloads
    }

    public convenience init(handle: any AppHandleProtocol) {
        self.init(
            queuePins: {
                try await handle.transfers().queuePinReleases(releaseIds: $0)
            },
            unpinReleases: {
                let unpinned = try await handle.transfers()
                    .unpinReleases(releaseIds: $0)
                if unpinned.isEmpty { throw StorageActionDidNothing() }
            },
            setDownloadsPaused: {
                try await handle.transfers().setDownloadsPaused(paused: $0)
            },
            cancelDownload: {
                try await handle.transfers().cancelDownload(releaseId: $0)
            },
            retryDownload: {
                try await handle.transfers().retryDownload(releaseId: $0)
            },
            setAskBeforeUnpinning: {
                try await handle.settings().setAskBeforeUnpinning(enabled: $0)
            },
            setMaxConcurrentDownloads: {
                try await handle.settings().setMaxConcurrentDownloads(n: $0)
            }
        )
    }

    #if DEBUG
        // periphery:ignore
        public static func stub() -> Downloads { Downloads() }
    #endif
}
