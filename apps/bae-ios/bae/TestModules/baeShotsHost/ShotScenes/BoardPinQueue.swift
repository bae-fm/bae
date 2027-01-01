@testable import BaeKitStore

@testable import BaeKit

/// The pin queue that the Pinning boards list.
enum BoardPinQueue {
    /// Late Arrivals pinning 120 MB of its 344 MB, then Winter Kitchen and
    /// Glass Harbor queued.
    static let pinning: [BridgeDownloadOp] = [
        pin("late-arrivals", "Late Arrivals", files: 10, megabytes: 344, state: .active),
        pin("winter-kitchen", "Winter Kitchen", files: 10, megabytes: 331, state: .queued),
        pin("glass-harbor", "Glass Harbor", files: 9, megabytes: 356, state: .queued),
    ]

    static let pinningCounts = counts([
        BridgeCountLabel(key: "core.queue.pinning", count: 1),
        BridgeCountLabel(key: "core.queue.queued_to_pin", count: 2),
    ])

    /// The pin queue's latest progress: Late Arrivals 120 MB in.
    static let progress: LatestStream<BridgeDownloadTransferProgress> = .downloads(
        holding: [
            "late-arrivals": BridgeDownloadTransferProgress(
                bytesDone: 120_000_000,
                bytesTotal: 344_000_000,
                fraction: 0.35,
                throughputBps: nil
            )
        ]
    )

    /// Late Arrivals failed, then a release the library has since dropped,
    /// queued.
    static let failed: [BridgeDownloadOp] = [
        pin(
            "late-arrivals",
            "Late Arrivals",
            files: 10,
            megabytes: 344,
            state: .failed(
                error: .Diagnostic(
                    category: .network,
                    detail: "Dropbox answered 503: service unavailable"
                )
            )
        ),
        pin("dropped", nil, files: 4, megabytes: 120, state: .queued),
    ]

    static let failedCounts = counts(
        [
            BridgeCountLabel(key: "core.queue.failed", count: 1),
            BridgeCountLabel(key: "core.queue.queued_to_pin", count: 1),
        ],
        hasFailures: true
    )

    static let noCounts = counts([])

    /// The board's three releases queued while the computer that keeps the
    /// library does not answer.
    static let waiting = pinning.map { op in
        var queued = op
        queued.state = .queued
        return queued
    }

    static let waitingCounts = counts(
        [BridgeCountLabel(key: "core.queue.queued_to_pin", count: 3)],
        wait: .computer(computer: BoardSync.computer)
    )

    private static func pin(
        _ id: String,
        _ title: String?,
        files: UInt64,
        megabytes: UInt64,
        state: BridgeDownloadState
    ) -> BridgeDownloadOp {
        BridgeDownloadOp(
            releaseId: id,
            kind: .pin,
            fileCount: files,
            totalSize: megabytes * 1_000_000,
            release: title.map { BridgeQueuedRelease(title: $0) },
            createdAt: 0,
            state: state
        )
    }

    private static func counts(
        _ pinSummary: [BridgeCountLabel],
        hasFailures: Bool = false,
        wait: BridgeQueueWait? = nil
    ) -> BridgeDownloadCounts {
        BridgeDownloadCounts(
            pinSummary: pinSummary,
            hasEntries: !pinSummary.isEmpty,
            hasFailures: hasFailures,
            wait: wait,
            paused: false
        )
    }
}
