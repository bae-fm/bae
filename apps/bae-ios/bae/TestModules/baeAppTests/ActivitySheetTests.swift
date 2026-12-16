import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The Activity sheet's status, navigation and queue controls (§6.4).
@MainActor
final class ActivitySheetTests: XCTestCase {
    func testOpeningActivityShowsSyncingAndThePinningCount() async throws {
        let library = FakeLibrary()
        TransferTestLibrary.showActivity(in: library)
        library.handle.fakeSync.syncing.values.owe(BridgeSyncing(syncing: true))
        let screen = try await TransferTestLibrary.show(library, for: self)
        let activity = try await screen.element(.button("Activity"))
        try await screen.checkWork(.openTransferActivity) {
            try activity.activate(menus: screen.menus)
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
            try done.activate(menus: screen.menus)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.button("Activity")))
    }

    func testPinningOpensThePinQueue() async throws {
        let counts = BridgeDownloadCounts(
            total: BridgeDownloadProgress(queued: 1, active: 1, failed: 0),
            hasEntries: true,
            hasFailures: false,
            wait: nil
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
        try await screen.checkWork(
            .openPinningFromActivity,
            until: {
                library.line.calls.all.contains { $0.name == "transfers.subscribeListView" }
            }
        ) {
            try pinning.activate(menus: screen.menus)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.text("Pins at once")))
        XCTAssertNotNil(screen.find(.text("Lines Across the Kiln")))
        XCTAssertNotNil(screen.find(.text("Release no longer in library")))
        XCTAssertNotNil(screen.find(.text("2 files · 28 MB")))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "transfers.subscribeListCount" }
                .map(\.arguments),
            ["downloads"]
        )
    }

    func testPauseInActivityPausesPinningAndKeepsTheSheetOpen() async throws {
        let library = FakeLibrary()
        TransferTestLibrary.showActivity(in: library)
        let screen = try await openActivity(library)
        let pause = try await screen.element(.button("Pause"))
        try await screen.checkWork(.pausePinningFromActivity) {
            try pause.activate(menus: screen.menus)
            try await screen.untilSettled()
            library.handle.fakeSync.pinningLine.values.owe(
                TransferTestLibrary.pinningLine(paused: true)
            )
        }

        XCTAssertNotNil(screen.find(.button("Pinning Paused")))
        XCTAssertNotNil(screen.find(.button("Resume")))
        expectPauseCall("true", in: library)
    }

    func testResumeInActivityResumesPinningAndKeepsTheSheetOpen() async throws {
        let library = FakeLibrary()
        TransferTestLibrary.showActivity(paused: true, in: library)
        let screen = try await openActivity(library)
        let resume = try await screen.element(.button("Resume"))
        try await screen.checkWork(.resumePinningFromActivity) {
            try resume.activate(menus: screen.menus)
            try await screen.untilSettled()
            library.handle.fakeSync.pinningLine.values.owe(TransferTestLibrary.pinningLine())
        }

        XCTAssertNotNil(screen.find(.button("Pinning 1 of 3 releases")))
        XCTAssertNotNil(screen.find(.button("Pause")))
        expectPauseCall("false", in: library)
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
        try await screen.checkWork(
            .openSyncFromActivity,
            until: {
                library.line.calls.all.contains { $0.name == "generateRestoreCode" }
            }
        ) {
            try settings.activate(menus: screen.menus)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.text("Sync failed")))
        XCTAssertNotNil(screen.find(.button(starting: "Library")))
        XCTAssertEqual(library.line.calls.all.filter { $0.name == "generateRestoreCode" }.count, 1)
    }

    func testTappingTheSyncProblemShowsItsAlert() async throws {
        let library = FakeLibrary()
        showSyncFailure(in: library)
        let screen = try await openActivity(library)
        let problem = try await screen.element(.any(starting: "Could not reach the cloud"))
        try await screen.checkWork(
            .showActivityProblem,
            until: {
                screen.work.work(of: "IosErrorDetails") != nil
            }
        ) {
            try problem.activate(menus: screen.menus)
        }

        XCTAssertNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.button("OK")))
        XCTAssertNotNil(
            screen.find(.any(containing: "The provider refused the connection.")),
            screen.elements.map(\.label).joined(separator: " / ")
        )
    }

    func testDismissHidesTheSyncProblem() async throws {
        let library = FakeLibrary()
        showSyncFailure(in: library)
        let screen = try await openActivity(library)
        let dismiss = try await screen.element(.button("Dismiss"))
        try await screen.checkWork(
            .dismissActivityProblem,
            until: {
                screen.work.work(of: "IosContentUnavailable") != nil
            }
        ) {
            try dismiss.activate(menus: screen.menus)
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
                moving: false,
                held: false,
                failure: .Diagnostic(
                    category: .network,
                    detail: "The provider refused the connection."
                )
            )
        )
        var status = BridgeSyncStatusSnapshot.fakeSynced()
        status.shown = BridgeSyncShown(
            status: .syncFailed,
            statusKey: "core.sync.failed",
            shortStatusKey: "core.sync.failed",
            tone: .danger,
            cause: nil,
            fix: nil,
            lastSynced: nil
        )
        library.handle.fakeSync.syncStatus.values.owe(status)
    }

    private func expectPauseCall(
        _ arguments: String,
        in library: FakeLibrary,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "setDownloadsPaused" }.map(\.arguments),
            [arguments],
            file: file,
            line: line
        )
    }
}
