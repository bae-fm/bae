import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person pins, unpins or moves a release from its Storage sheet, on the
/// album's page over a fake core. Each test checks the call the action makes
/// and what the sheet then shows, and each view's work against its budget.
///
/// Spec, §4.2 and §4.3: the Storage sheet offers the release's storage
/// actions; Unpin and Move to cloud ask first.
@MainActor
@Suite("Storage actions from an album's page", .serialized)
struct AlbumPageStorageActionTests {
    private static let released = "[\"\(PageAlbum.releaseId)\"]"

    @Test("Pin queues the release's files to download to this Mac")
    func pinQueuesTheRelease() async throws {
        try await Self.open(
            band(.inStorage(pinned: false), actions: [.pin]),
            then: band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .queued
            )
        ) { run, sheet in
            let pin = try await run.layerControl(containing: "Pin", "Pin")
            let over = try await run.overBudget(
                .storageAction(.pinRelease),
                settling: "the pin to queue",
                until: { !run.calls("queuePinReleases").isEmpty }
            ) {
                try run.press(pin)
            }
            #expect(run.calls("queuePinReleases") == [Self.released])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            _ = try await run.layerControl(
                containing: "Cancel pinning",
                "Cancel pinning"
            )
            _ = sheet
        }
    }

    @Test("Cancel pinning ends the pin that waits to download")
    func cancelPinningEndsTheQueuedPin() async throws {
        try await Self.open(
            band(
                .inStorage(pinned: false),
                actions: [.pin],
                download: .queued
            ),
            then: band(.inStorage(pinned: false), actions: [.pin])
        ) { run, _ in
            let cancel = try await run.layerControl(
                containing: "Cancel pinning",
                "Cancel pinning"
            )
            let over = try await run.overBudget(
                .storageAction(.cancelPinning),
                settling: "the pin to end",
                until: { !run.calls("cancelDownload").isEmpty }
            ) {
                try run.press(cancel)
            }
            #expect(run.calls("cancelDownload") == [PageAlbum.releaseId])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Unpin asks before it removes the release's files from this Mac")
    func unpinAsksFirst() async throws {
        try await Self.open(
            band(.inStorage(pinned: true), actions: [.unpin])
        ) { run, sheet in
            let unpin = try await run.layerControl(
                named: "Unpin",
                "Unpin"
            )
            let over = try await run.overBudget(
                .storageAction(.askToUnpinRelease),
                settling: "the question to show",
                until: { sheet.attachedSheet != nil }
            ) {
                try run.press(unpin)
            }
            #expect(run.calls("unpinReleases").isEmpty)
            let question = try #require(sheet.attachedSheet)
            let words = try run.layerWords(in: question)
            #expect(
                words.contains { $0.hasPrefix("Unpin ") },
                "\(words)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Move to cloud asks before it moves the release")
    func moveToCloudAsksFirst() async throws {
        try await Self.open(
            band(.onOneDevice, actions: [.upload])
        ) { run, sheet in
            let move = try await run.layerControl(
                named: "Move to cloud",
                "Move to cloud"
            )
            let over = try await run.overBudget(
                .storageAction(.askToMoveReleaseToCloud),
                settling: "the question to show",
                until: { sheet.attachedSheet != nil }
            ) {
                try run.press(move)
            }
            #expect(run.calls("uploadReleases").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The album's page with its Storage sheet open on a release whose
    /// storage reads as `first`, and as `then` once an action changes it.
    private static func open(
        _ first: BridgeReleaseStorageBand,
        then next: BridgeReleaseStorageBand? = nil,
        _ body: (HarnessWindow, NSWindow) async throws -> Void
    ) async throws {
        try await PageAlbum.open(
            storage: first,
            change: next.map { .storage($0) }
        ) { run in
            try await run.withKeyFocus {
                let options = try run.enabledElement(named: "Album options")
                try run.click(centerOf: options)
                try await run.chooseInMenu("Manage storage…")
                let sheet = try await run.openSheet()
                try await body(run, sheet)
            }
        }
    }

    private func band(
        _ state: BridgeReleaseStorageState,
        actions: [BridgeReleaseStorageAction],
        download: BridgeReleaseDownloadStatus? = nil
    ) -> BridgeReleaseStorageBand {
        Self.band(state, actions: actions, download: download)
    }

    private static func band(
        _ state: BridgeReleaseStorageState,
        actions: [BridgeReleaseStorageAction],
        download: BridgeReleaseDownloadStatus? = nil
    ) -> BridgeReleaseStorageBand {
        var band = BridgeReleaseStorageBand.fakeOnOneDevice
        band.storageState = state
        band.storageActions = actions
        band.downloadStatus = download
        return band
    }
}
