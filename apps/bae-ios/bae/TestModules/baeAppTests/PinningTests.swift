import BaeKit
import FakeCore
import IosStorage
import SwiftUI
import XCTest

@testable import baeAppTestSupport

/// The Pinning screen sends queue controls to core and draws its answers (§4.3).
@MainActor
final class PinningTests: HostedTestCase {
    func testPauseStopsTheQueue() async throws {
        let (library, screen) = try await openPinning()
        let pause = try await screen.element(.button("Pause"))
        try await screen.checkWork(.pausePinQueue) {
            try await screen.activate(pause)
            try await screen.untilSettled()
            library.handle.fakeTransfers.oweDownloadCounts(counts(wait: .paused))
        }

        XCTAssertNotNil(screen.find(.button("Resume")))
        XCTAssertNotNil(screen.find(.any(containing: "queued to pin · Paused")))
        library.expectCall("setDownloadsPaused", "true")
    }

    func testResumeStartsTheQueue() async throws {
        let (library, screen) = try await openPinning(wait: .paused)
        let resume = try await screen.element(.button("Resume"))
        try await screen.checkWork(.resumePinQueue) {
            try await screen.activate(resume)
            try await screen.untilSettled()
            library.handle.fakeTransfers.oweDownloadCounts(counts())
        }

        XCTAssertNotNil(screen.find(.button("Pause")))
        XCTAssertNil(screen.find(.any(containing: "queued to pin · Paused")))
        library.expectCall("setDownloadsPaused", "false")
    }

    func testRetryInTheNavBarRetriesTheQueue() async throws {
        let (library, screen) = try await openPinning(failed: true)
        let retry = try XCTUnwrap(screen.all(.button("Retry")).first)
        XCTAssertTrue(retry.isEnabled)
        try await screen.checkWork(.retryPinQueue) {
            try await screen.activate(retry)
            try await screen.untilSettled()
            oweQueuedPin(in: library)
        }

        XCTAssertNotNil(screen.find(.text("Queued to pin")))
        XCTAssertNil(screen.find(.button("Details")))
        library.expectCall("retryDownloads", "")
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "retryDownload" })
    }

    func testRetryOnAFailedRowRetriesItsRelease() async throws {
        let (library, screen) = try await openPinning(failed: true)
        let details = try await screen.element(.button("Details"))
        let retry = try XCTUnwrap(
            screen.all(.button("Retry")).first { abs($0.frame.midY - details.frame.midY) < 1 }
        )
        try await screen.checkWork(.retryPin) {
            try await screen.activate(retry)
            try await screen.untilSettled()
            oweQueuedPin(in: library)
        }

        XCTAssertNotNil(screen.find(.text("Queued to pin")))
        XCTAssertNil(screen.find(.button("Details")))
        library.expectCall("retryDownload", "queued-release")
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "retryDownloads" })
    }

    func testDetailsShowsWhyThePinFailed() async throws {
        let (_, screen) = try await openPinning(failed: true)
        let details = try await screen.element(.button("Details"))
        try await screen.checkWork(.showPinFailure) {
            try await screen.activate(details)
        }

        XCTAssertNotNil(screen.find(.button("OK")))
        for shown in ["There is no space left. Free up some space.", Self.fullDiskCause] {
            XCTAssertNotNil(
                screen.find(.any(containing: shown)),
                screen.elements.map(\.label).joined(separator: " / ")
            )
        }
    }

    func testCancelSendsTheReleaseInThatRow() async throws {
        let (library, screen) = try await openPinning()
        let cancel = try await screen.element(.button("Cancel"))
        try await screen.checkWork(.cancelPin) {
            try await screen.activate(cancel)
            try await screen.untilSettled()
            library.handle.fakeTransfers.oweDownloadCounts(counts(empty: true))
            library.handle.fakeTransfers.oweDownloadRows([])
        }

        XCTAssertNotNil(screen.find(.text("Nothing to pin")))
        library.expectCall("cancelDownload", "queued-release")
    }

    func testChoosingPinsAtOnceShowsTheSavedCount() async throws {
        let (library, screen) = try await openPinning()
        XCTAssertEqual((1...8).compactMap { screen.find(.button(String($0))) }.count, 8)
        XCTAssertTrue(try XCTUnwrap(screen.find(.button("3"))).isSelected)
        let choice = try await screen.element(.button("5"))
        try await screen.checkWork(.choosePinsAtOnce) {
            try await screen.activate(choice)
            try await screen.untilSettled()
            var config = BridgeConfig.fake()
            config.maxConcurrentDownloads = 5
            library.handle.fakeSettings.config.values.owe(config)
        }

        XCTAssertTrue(try XCTUnwrap(screen.find(.button("5"))).isSelected)
        library.expectCall("setMaxConcurrentDownloads", "5")
    }

    func testBackReturnsToTheLibrary() async throws {
        let library = pinningLibrary()
        TransferTestLibrary.showActivity(in: library)
        let screen = try await TransferTestLibrary.show(library, for: self)
        try await screen.tap(.button("Activity"))
        try await screen.untilSettled()
        try await screen.tap(.button(starting: "Pinning "))
        try await screen.untilSettled()
        let back = try await screen.element(.button("Albums"))
        let callsBeforeBack = library.line.calls.all.count
        try await screen.checkWork(.leavePinning) {
            try await screen.activate(back)
        }

        XCTAssertNotNil(screen.find(.button(starting: "Twelve Discs")))
        XCTAssertNil(screen.find(.text("Pins at once")))
        XCTAssertTrue(
            library.line.calls.all.dropFirst(callsBeforeBack)
                .contains {
                    $0.name == "TransfersListViewSubscription.cancel"
                }
        )
    }

    private func openPinning(failed: Bool = false, wait: BridgeQueueWait? = nil)
        async throws -> (FakeLibrary, HostedScreen)
    {
        let library = pinningLibrary(failed: failed, wait: wait)
        let screen = try await HostedScreen.fakeView(
            IosStoragePinning(back: Text("Albums")),
            in: library,
            for: self
        )
        try await screen.untilSettled()
        _ = try XCTUnwrap(screen.find(.text("The Window Above the Workshop")))
        return (library, screen)
    }

    private func pinningLibrary(failed: Bool = false, wait: BridgeQueueWait? = nil) -> FakeLibrary {
        FakeLibrary(
            transfers: .init(
                downloads: [row(failed: failed)],
                downloadCounts: counts(failed: failed, wait: wait)
            )
        )
    }

    private static let fullDiskCause = "No space left on device (os error 28)"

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
            state: failed
                ? .failed(error: .Diagnostic(category: .diskFull, detail: Self.fullDiskCause))
                : .queued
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
            wait: wait,
            paused: wait == .paused
        )
    }
}
