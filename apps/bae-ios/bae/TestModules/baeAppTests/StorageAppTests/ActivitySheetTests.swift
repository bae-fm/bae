import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The Activity sheet's status, navigation and queue controls (§6.4).
@MainActor
final class ActivitySheetTests: HostedTestCase {
    func testOpeningActivityShowsSyncingAndThePinningCount() async throws {
        let library = FakeLibrary()
        TransferTestLibrary.showActivity(in: library)
        library.handle.fakeSync.syncing.values.owe(BridgeSyncing(syncing: true))
        let screen = try await TransferTestLibrary.show(library, for: self)
        let activity = try await screen.element(.button("Activity"))
        try await screen.checkWork(.openTransferActivity) {
            try await screen.activate(activity)
        }

        XCTAssertNotNil(screen.find(.text("Syncing changes")))
        XCTAssertNil(screen.find(.button("Syncing changes")))
        XCTAssertNotNil(screen.find(.button("Pinning 1 of 3 releases")))
    }

    func testDoneClosesActivity() async throws {
        let library = FakeLibrary()
        TransferTestLibrary.showActivity(in: library)
        let screen = try await openActivity(library)
        let done = try await screen.element(.button("Done"))
        try await screen.checkWork(.closeTransferActivity) {
            try await screen.activate(done)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.button("Activity")))
    }

    func testMetadataThatWaitsKeepsTheSheetOpenUntilDone() async throws {
        let library = FakeLibrary()
        library.handle.fakeSync.syncIndicator.values.owe(metadataIndicator(waits: false))
        library.handle.fakeSync.metadataLine.values.owe(metadataLine(wait: nil))
        let screen = try await openActivity(library)
        XCTAssertNotNil(screen.find(.text("Downloading metadata")))
        XCTAssertNotNil(screen.find(.text("3 of 12 people")))

        library.handle.fakeSync.syncIndicator.values.owe(metadataIndicator(waits: true))
        library.handle.fakeSync.metadataLine.values.owe(metadataLine(wait: .musicBrainzBusy))
        try await screen.untilSettled()
        XCTAssertNotNil(screen.find(.text("MusicBrainz is busy")))

        let done = try await screen.element(.button("Done"))
        try await screen.checkWork(.closeActivityWhileMetadataWaits) {
            try await screen.activate(done)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNil(screen.find(.button("Activity")))
    }

    /// The indicator while metadata downloads, or while the downloads wait.
    private func metadataIndicator(waits: Bool) -> BridgeSyncIndicator {
        BridgeSyncIndicator(
            ring: waits ? nil : .fills(line: .downloadingMetadata),
            held: false,
            metadataWaiting: waits,
            failure: nil,
            fullDisk: nil
        )
    }

    /// The Downloading metadata line, three of twelve people done.
    private func metadataLine(wait: BridgeMetadataWait?) -> BridgeMetadataActivity {
        BridgeMetadataActivity(
            batch: BridgeTransferBatch(done: 3, total: 12),
            share: 0.25,
            wait: wait
        )
    }

    func testPinningOpensThePinQueue() async throws {
        let counts = BridgeDownloadCounts(
            pinSummary: [
                BridgeCountLabel(key: "core.queue.pinning", count: 1),
                BridgeCountLabel(key: "core.queue.queued_to_pin", count: 1),
            ],
            hasEntries: true,
            hasFailures: false,
            wait: nil,
            paused: false
        )
        let active = BridgeDownloadOp(
            releaseId: "active-pin",
            kind: .pin,
            fileCount: 3,
            totalSize: 52_000_000,
            release: BridgeQueuedRelease(title: "Lines Across the Kiln"),
            createdAt: 1,
            state: .active
        )
        let queued = BridgeDownloadOp(
            releaseId: "queued-pin",
            kind: .pin,
            fileCount: 2,
            totalSize: 28_000_000,
            release: nil,
            createdAt: 2,
            state: .queued
        )
        let library = FakeLibrary(
            transfers: .init(downloads: [active, queued], downloadCounts: counts)
        )
        TransferTestLibrary.showActivity(in: library)
        let screen = try await openActivity(library)
        let pinning = try await screen.element(.button("Pinning 1 of 3 releases"))
        try await screen.checkWork(.openPinningFromActivity) {
            try await screen.activate(pinning)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.text("Pins at once")))
        XCTAssertNotNil(screen.find(.text("Lines Across the Kiln")))
        XCTAssertNotNil(screen.find(.text("Release no longer in library")))
        XCTAssertNotNil(screen.find(.text("2 files · 28 MB")))
        library.expectCall("transfers.subscribeListCount", "downloads")
    }

    func testPauseInActivityPausesPinningAndKeepsTheSheetOpen() async throws {
        let library = FakeLibrary()
        TransferTestLibrary.showActivity(in: library)
        let screen = try await openActivity(library)
        let pause = try await screen.element(.button("Pause"))
        try await screen.checkWork(.pausePinningFromActivity) {
            try await screen.activate(pause)
            try await screen.untilSettled()
            library.handle.fakeSync.pinningLine.values.owe(
                TransferTestLibrary.pinningLine(paused: true)
            )
        }

        XCTAssertNotNil(screen.find(.button("Pinning Paused")))
        XCTAssertNotNil(screen.find(.button("Resume")))
        library.expectCall("setDownloadsPaused", "true")
    }

    func testResumeInActivityResumesPinningAndKeepsTheSheetOpen() async throws {
        let library = FakeLibrary()
        TransferTestLibrary.showActivity(paused: true, in: library)
        let screen = try await openActivity(library)
        let resume = try await screen.element(.button("Resume"))
        try await screen.checkWork(.resumePinningFromActivity) {
            try await screen.activate(resume)
            try await screen.untilSettled()
            library.handle.fakeSync.pinningLine.values.owe(TransferTestLibrary.pinningLine())
        }

        XCTAssertNotNil(screen.find(.button("Pinning 1 of 3 releases")))
        XCTAssertNotNil(screen.find(.button("Pause")))
        library.expectCall("setDownloadsPaused", "false")
    }

    func testOpenSyncSettingsFromAFailureShowsTheSyncPage() async throws {
        let library = FakeLibrary(
            recordedStorage: BridgeRecordedStorage(
                location: .s3(
                    bucket: "fixture-library",
                    region: "us-east-1",
                    endpoint: nil,
                    profile: nil
                ),
                access: .s3AccessKey(accessKeyId: "fixture-key")
            ),
            restoreCode: BridgeRestoreCodeShare(
                code: "fixture-code",
                maskedGroups: ["XXXX"],
                qrText: "fixture-code"
            )
        )
        showSyncFailure(in: library)
        let screen = try await openActivity(library)
        let settings = try await screen.element(.button("Open sync settings"))
        try await screen.checkWork(.openSyncFromActivity) {
            try await screen.activate(settings)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.text("Sync failed")))
        XCTAssertNotNil(screen.find(.button(starting: "Library")))
        library.expectCall("generateRestoreCode")
    }

    func testTappingTheSyncProblemShowsItsAlert() async throws {
        let library = FakeLibrary()
        showSyncFailure(in: library)
        let screen = try await openActivity(library)
        let problem = try await screen.element(.any(starting: "Could not reach the cloud"))
        try await screen.checkWork(.showActivityProblem) {
            try await screen.activate(problem)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.button("OK")))
        XCTAssertNotNil(
            screen.find(.any(containing: "The provider refused the connection.")),
            screen.elements.map(\.label).joined(separator: " / ")
        )
    }

    func testAFullDiskOpensItsLineAndCauses() async throws {
        let library = FakeLibrary()
        library.handle.fakeSync.syncIndicator.values.owe(
            BridgeSyncIndicator(
                ring: nil,
                held: false,
                metadataWaiting: false,
                failure: nil,
                fullDisk: .Diagnostic(category: .diskFull, detail: "os error 28")
            )
        )
        let screen = try await openActivity(library)
        let problem = try await screen.element(.any(starting: "bae could not save a change"))
        try await screen.checkWork(.showActivityProblem) {
            try await screen.activate(problem)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.button("OK")))
        for said in ["There is no space left. Free up some space.", "os error 28"] {
            XCTAssertNotNil(
                screen.find(.any(containing: said)),
                screen.elements.map(\.label).joined(separator: " / ")
            )
        }
    }

    func testDismissHidesTheSyncProblem() async throws {
        let library = FakeLibrary()
        showSyncFailure(in: library)
        let screen = try await openActivity(library)
        let dismiss = try await screen.element(.button("Dismiss"))
        try await screen.checkWork(.dismissActivityProblem) {
            try await screen.activate(dismiss)
        }

        XCTAssertNil(screen.find(.any(starting: "Could not reach the cloud")))
        XCTAssertNil(screen.find(.button("Open sync settings")))
        XCTAssertNotNil(screen.find(.button("Done")))
        XCTAssertNotNil(
            screen.find(.any(starting: "Everything is up to date")),
            screen.elements.map(\.label).joined(separator: " / ")
        )
    }

    private func openActivity(_ library: FakeLibrary) async throws -> HostedScreen {
        let screen = try await TransferTestLibrary.show(library, for: self)
        try await screen.tap(.button("Activity"))
        try await screen.untilSettled()
        return screen
    }

    private func showSyncFailure(in library: FakeLibrary) {
        library.handle.fakeSync.syncIndicator.values.owe(
            BridgeSyncIndicator(
                ring: nil,
                held: false,
                metadataWaiting: false,
                failure: .Diagnostic(
                    category: .network,
                    detail: "The provider refused the connection."
                ),
                fullDisk: nil
            )
        )
        var status = BridgeSyncStatusSnapshot.fakeSynced()
        status.shown = BridgeSyncShown(
            status: BridgeMessage(key: "core.sync.failed", args: []),
            shortStatus: BridgeMessage(key: "core.sync.failed", args: []),
            tone: .danger,
            cause: nil,
            fix: nil,
            lastSynced: nil
        )
        library.handle.fakeSync.syncStatus.values.owe(status)
    }
}
