@testable import BaeKitServices
@testable import BaeKitStore
import Foundation
import ScratchDefaults

@testable import BaeKit
@testable import IosServices

/// What the Settings boards show: Home music in Dropbox, synced, pausing
/// between sides, with the System theme, the Midnight
/// tone and the Pink accent; its ratings, its receivers, and the pin queue
/// the Pinning boards list.
enum BoardSettings {
    /// The open library's settings as the Settings boards show them,
    /// pausing between sides, with Play on other devices on when
    /// `castEnabled`.
    static func config(castEnabled: Bool = false) -> Config {
        var config = BoardConfig.homeMusic
        config.pauseBetweenSides = true
        config.castEnabled = castEnabled
        return Config(bridge: config)
    }

    /// The app's own settings as the boards show them: the System theme,
    /// the Midnight tone, the Pink accent, and restoring on launch.
    @MainActor
    static func defaults() -> UserDefaults {
        let defaults = ScratchDefaults()
        defaults.set(SurfaceTone.midnight.rawValue, forKey: "appearance.tone")
        return defaults
    }

    static let synced = snapshot(.fixtureSynced)
    static let offline = snapshot(.fixtureOffline)
    /// A library whose cloud has no room left.
    static let cloudFull = snapshot(
        BridgeSyncShown(
            status: BridgeMessage(key: "core.sync.status.storage_full", args: []),
            shortStatus: BridgeMessage(key: "core.sync.status.storage_full", args: []),
            tone: .danger,
            cause: nil,
            fix: nil,
            lastSynced: nil
        )
    )

    /// The library on Ana's Mac, which does not answer.
    @MainActor
    static var noAnswer: BridgeSyncStatusSnapshot {
        snapshot(BoardSync.noAnswer, home: BoardSync.cloudHome(of: BoardSync.keptOn))
    }

    private static func snapshot(
        _ shown: BridgeSyncShown,
        home: BridgeCloudHome = .recorded(location: BoardSync.dropbox)
    ) -> BridgeSyncStatusSnapshot {
        BridgeSyncStatusSnapshot(
            shown: shown,
            setupRunning: false,
            cloudHome: home,
            undoneSetup: nil
        )
    }

    /// Stars for albums and Heart for tracks, which an admin can change.
    static func ratings(canChange: Bool) -> BridgeRatingSystems {
        BridgeRatingSystems(albums: .stars, tracks: .heart, canChange: canChange)
    }

    /// Ana, counted with another person and three devices in all.
    static let people = BridgeMembersView(
        own: BoardLibrary.ana.own,
        others: [],
        members: 2,
        devices: 3
    )

    /// Ana renaming the library to Our music, `state`.
    static func rename(_ state: BridgeAdminChangeState)
        -> [BridgeAdminChangePlace: [BridgeAdminChange]]
    {
        [
            .library: [
                BridgeAdminChange(
                    operation: 1,
                    change: .renameLibrary(name: "Our music"),
                    state: state
                )
            ]
        ]
    }

    static let livingRoom = receiver(
        "living-room",
        "Living Room",
        .cast,
        model: "Google Nest Audio"
    )
    static let kitchen = receiver("kitchen", "Kitchen", .airPlay)
    static let den = receiver("den", "Den receiver", .dlna)

    /// Playing on Living Room, with Kitchen and Den receiver found.
    static let receivers = [
        BridgeListedCastReceiver(receiver: livingRoom, isCasting: true),
        BridgeListedCastReceiver(receiver: kitchen, isCasting: false),
        BridgeListedCastReceiver(receiver: den, isCasting: false),
    ]

    private static func receiver(
        _ id: String,
        _ name: String,
        _ kind: BridgeRendererKind,
        model: String? = nil
    ) -> BridgeCastReceiver {
        BridgeCastReceiver(
            id: id,
            name: name,
            kind: kind,
            model: model,
            address: "192.168.1.42",
            takesVolume: true
        )
    }

    /// Late Arrivals pinning 120 MB of its 344 MB, then Winter Kitchen and
    /// Glass Harbor queued.
    static let pinQueue: [BridgeDownloadOp] = [
        pin("late-arrivals", "Late Arrivals", files: 10, megabytes: 344, state: .active),
        pin("winter-kitchen", "Winter Kitchen", files: 10, megabytes: 331, state: .queued),
        pin("glass-harbor", "Glass Harbor", files: 9, megabytes: 356, state: .queued),
    ]

    static let pinCounts = counts([
        BridgeCountLabel(key: "core.queue.pinning", count: 1),
        BridgeCountLabel(key: "core.queue.queued_to_pin", count: 2),
    ])

    /// The pin queue's latest progress: Late Arrivals 120 MB in.
    static let pinProgress: LatestStream<BridgeDownloadTransferProgress> = .downloads(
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
    static let failedPinQueue: [BridgeDownloadOp] = [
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

    static let failedPinCounts = counts(
        [
            BridgeCountLabel(key: "core.queue.failed", count: 1),
            BridgeCountLabel(key: "core.queue.queued_to_pin", count: 1),
        ],
        hasFailures: true
    )

    static let noPinCounts = counts([])

    /// The board's three releases queued while the computer that keeps the
    /// library does not answer.
    static let waitingPinQueue = pinQueue.map { op in
        var waiting = op
        waiting.state = .queued
        return waiting
    }

    static let waitingPinCounts = counts(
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

    /// The releases the Releases page lists, in the board's order, the last
    /// of them only on `otherDevice`.
    static func phoneReleases(otherDevice: String) -> [BridgePhoneReleaseRow] {
        [
            release("copper-sky", "Copper Sky", "Odile Fen", megabytes: 388, .pinned),
            release("driftwood", "Driftwood", "Mara Quill", megabytes: 301, .pinned),
            release("ember-fields", "Ember Fields", "Mara Quill", megabytes: 453, .pinned),
            release("glass-harbor", "Glass Harbor", "Ines Varga Trio", megabytes: 356, .inCloud),
            release(
                "late-arrivals",
                "Late Arrivals",
                "The Cold Assassins",
                megabytes: 344,
                .pinned
            ),
            release("low-tide-hours", "Low Tide Hours", "Mara Quill", megabytes: 402, .pinned),
            release("salt-meridian", "Salt Meridian", "Odile Fen", megabytes: 512, .pinned),
            release(
                "winter-kitchen",
                "Winter Kitchen",
                "Odile Fen",
                megabytes: 331,
                .onAnotherDevice(device: .active(name: otherDevice))
            ),
        ]
    }

    private static func release(
        _ id: String,
        _ title: String,
        _ artist: String,
        megabytes: UInt64,
        _ place: BridgePhoneReleasePlace
    ) -> BridgePhoneReleaseRow {
        BridgePhoneReleaseRow(
            releaseId: id,
            title: title,
            artistLine: .named(artist),
            totalSize: megabytes * 1_000_000,
            place: place,
            cover: BoardArtwork.ref(title)
        )
    }

    /// Settings reads that answer nothing and writes that do nothing, for a
    /// scene to fill in with what its screen shows.
    static func calls(
        libraryName: @escaping @MainActor @Sendable () -> PulledValues<String> = unanswered,
        ratingSystems: @escaping @MainActor @Sendable () -> PulledValues<BridgeRatingSystems> =
            unanswered,
        unmeteredOnly: @escaping @MainActor @Sendable () -> PulledValues<Bool> = unanswered,
        downloadCounts: @escaping @MainActor @Sendable () -> PulledValues<BridgeDownloadCounts> =
            unanswered,
        downloadList: @escaping @Sendable () -> BridgeListQueries<BridgeDownloadOp> = {
            BridgeListQueries.fixed([], answers: UnansweredCount())
        },
        phoneReleaseList:
            @escaping @Sendable (BridgePhoneReleaseFilter)
            -> BridgeListQueries<BridgePhoneReleaseRow> = { _ in
                BridgeListQueries.fixed([], answers: UnansweredCount())
            }
    ) -> SettingsCalls {
        SettingsCalls(
            libraryName: libraryName,
            ratingSystems: ratingSystems,
            setRatingSystem: { _, _ in },
            unmeteredOnly: unmeteredOnly,
            setUnmeteredOnly: { _ in },
            downloadCounts: downloadCounts,
            downloadList: downloadList,
            retryDownloads: {},
            phoneReleaseList: phoneReleaseList
        )
    }

    /// What this iPhone keeps, as `measure` reads it; its commands do
    /// nothing.
    @MainActor
    static func storage(
        _ measure: @escaping @MainActor () -> PulledValues<BridgeDeviceStorage> = unanswered,
        deletionShare share: LatestStream<Double> = .beforeResetDeletion()
    ) -> DeviceStorageStore {
        DeviceStorageStore(
            deletionShare: share,
            deletionFeed: nil,
            subscribe: measure,
            clearCache: {},
            setCacheLimit: { _ in },
            deleteDataFromBeforeReset: {},
            bugReporter: BugReports(CoreBugReporter()),
            showError: { _ in }
        )
    }

    /// A read that never answers.
    nonisolated static func unanswered<Value: Sendable>() -> PulledValues<Value> {
        PulledValues(read: {
            try await Task.sleep(for: .seconds(3600))
            throw CancellationError()
        })
    }
}
