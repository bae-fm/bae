import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The Pinning screen sends queue controls to core and draws its answers (§4.3).
@MainActor
final class PinningTests: XCTestCase {
    func testPauseStopsTheQueue() async throws {
        let (library, screen) = try await openPinning()
        let pause = try await screen.element(.button("Pause"))
        try await screen.checkWork(.pausePinQueue) {
            try pause.activate(menus: screen.menus)
            try await screen.untilSettled()
            library.handle.fakeTransfers.oweDownloadCounts(counts(wait: .paused))
        }

        XCTAssertNotNil(screen.find(.button("Resume")))
        XCTAssertNotNil(screen.find(.any(containing: "queued to pin · Paused")))
        expectCall("setDownloadsPaused", "true", in: library)
    }

    func testResumeStartsTheQueue() async throws {
        let (library, screen) = try await openPinning(wait: .paused)
        let resume = try await screen.element(.button("Resume"))
        try await screen.checkWork(.resumePinQueue) {
            try resume.activate(menus: screen.menus)
            try await screen.untilSettled()
            library.handle.fakeTransfers.oweDownloadCounts(counts())
        }

        XCTAssertNotNil(screen.find(.button("Pause")))
        XCTAssertNil(screen.find(.any(containing: "queued to pin · Paused")))
        expectCall("setDownloadsPaused", "false", in: library)
    }

    func testRetryInTheNavBarRetriesTheQueue() async throws {
        let (library, screen) = try await openPinning(failed: true)
        let retry = try XCTUnwrap(screen.all(.button("Retry")).first)
        XCTAssertTrue(retry.isEnabled)
        try await screen.checkWork(.retryPinQueue) {
            try retry.activate(menus: screen.menus)
            try await screen.untilSettled()
            oweQueuedPin(in: library)
        }

        XCTAssertNotNil(screen.find(.text("Queued to pin")))
        XCTAssertNil(screen.find(.button("Details")))
        expectCall("retryDownloads", "", in: library)
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "retryDownload" })
    }

    func testRetryOnAFailedRowRetriesItsRelease() async throws {
        let (library, screen) = try await openPinning(failed: true)
        let details = try await screen.element(.button("Details"))
        let retry = try XCTUnwrap(
            screen.all(.button("Retry")).first { abs($0.frame.midY - details.frame.midY) < 1 }
        )
        try await screen.checkWork(.retryPin) {
            try retry.activate(menus: screen.menus)
            try await screen.untilSettled()
            oweQueuedPin(in: library)
        }

        XCTAssertNotNil(screen.find(.text("Queued to pin")))
        XCTAssertNil(screen.find(.button("Details")))
        expectCall("retryDownload", "queued-release", in: library)
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "retryDownloads" })
    }

    func testDetailsShowsWhyThePinFailed() async throws {
        let (_, screen) = try await openPinning(failed: true)
        let details = try await screen.element(.button("Details"))
        try await screen.checkWork(.showPinFailure) {
            try details.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(.button("OK")))
        XCTAssertNotNil(
            screen.find(.any(containing: "The storage provider refused the download.")),
            screen.elements.map(\.label).joined(separator: " / ")
        )
    }

    func testCancelSendsTheReleaseInThatRow() async throws {
        let (library, screen) = try await openPinning()
        let cancel = try await screen.element(.button("Cancel"))
        try await screen.checkWork(.cancelPin) {
            try cancel.activate(menus: screen.menus)
            try await screen.untilSettled()
            library.handle.fakeTransfers.oweDownloadCounts(counts(empty: true))
            library.handle.fakeTransfers.oweDownloadRows([])
        }

        XCTAssertNotNil(screen.find(.text("Nothing to pin")))
        expectCall("cancelDownload", "queued-release", in: library)
    }

    func testChoosingPinsAtOnceShowsTheSavedCount() async throws {
        let (library, screen) = try await openPinning()
        XCTAssertEqual((1...8).compactMap { screen.find(.button(String($0))) }.count, 8)
        XCTAssertTrue(try XCTUnwrap(screen.find(.button("3"))).isSelected)
        let choice = try await screen.element(.button("5"))
        try await screen.checkWork(.choosePinsAtOnce) {
            try choice.activate(menus: screen.menus)
            try await screen.untilSettled()
            var config = BridgeConfig.fake()
            config.maxConcurrentDownloads = 5
            library.handle.fakeSettings.config.values.owe(config)
        }

        XCTAssertTrue(try XCTUnwrap(screen.find(.button("5"))).isSelected)
        expectCall("setMaxConcurrentDownloads", "5", in: library)
    }

    func testBackReturnsToTheLibrary() async throws {
        let (_, screen) = try await openPinning()
        let back = try await screen.element(.button("Albums"))
        try await screen.checkWork(.leavePinning) {
            try back.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(.button(starting: "Twelve Discs")))
        XCTAssertNil(screen.find(.text("Pins at once")))
    }

    private func openPinning(failed: Bool = false, wait: BridgeQueueWait? = nil)
        async throws -> (FakeLibrary, HostedScreen)
    {
        let library = FakeLibrary(
            transfers: .init(
                downloads: [row(failed: failed)],
                downloadCounts: counts(failed: failed, wait: wait)
            )
        )
        TransferTestLibrary.showActivity(paused: wait == .paused, in: library)
        let screen = try await TransferTestLibrary.show(library, for: self)
        try await screen.tap(.button("Activity"))
        try await screen.tap(.button(starting: "Pinning "))
        try await screen.untilSettled("the pin queue to open") {
            library.line.calls.all.contains { $0.name == "transfers.subscribeListView" }
        }
        _ = try XCTUnwrap(screen.find(.text("The Window Above the Workshop")))
        return (library, screen)
    }

    private func oweQueuedPin(in library: FakeLibrary) {
        library.handle.fakeTransfers.oweDownloadCounts(counts())
        library.handle.fakeTransfers.oweDownloadRows([row(failed: false)])
    }

    private func row(failed: Bool) -> BridgeDownloadOp {
        BridgeDownloadOp(
            releaseId: "queued-release",
            kind: .pin,
            fileCount: 4,
            totalSize: 120_000_000,
            release: BridgeQueuedRelease(title: "The Window Above the Workshop"),
            createdAt: 1,
            state: failed ? .failed(error: "The storage provider refused the download.") : .queued
        )
    }

    private func counts(failed: Bool = false, wait: BridgeQueueWait? = nil, empty: Bool = false)
        -> BridgeDownloadCounts
    {
        BridgeDownloadCounts(
            total: BridgeDownloadProgress(
                queued: failed || empty ? 0 : 1,
                active: 0,
                failed: failed ? 1 : 0
            ),
            hasEntries: !empty,
            hasFailures: failed,
            wait: wait
        )
    }

    private func expectCall(
        _ name: String,
        _ arguments: String,
        in library: FakeLibrary,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == name }.map(\.arguments),
            [arguments],
            file: file,
            line: line
        )
    }
}
