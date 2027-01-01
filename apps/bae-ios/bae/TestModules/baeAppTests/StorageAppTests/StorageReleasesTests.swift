import BaeKit
import FakeCore
import IosServices
import IosSettings
import IosStorage
import SwiftUI
import XCTest

@testable import baeAppTestSupport

/// The Storage page opens Releases, whose segments pass a filter to core (§4.2, §4.7).
@MainActor
final class StorageReleasesTests: HostedTestCase {
    func testReleasesOpensTheReadOnlyList() async throws {
        let (library, screen) = try await openStorage()
        let releases = try await screen.element(.button("Releases"))
        let callsBeforeTap = library.line.calls.all.count
        try await screen.checkWork(.openStorageReleases) {
            try await screen.activate(releases)
        }

        assertRows(on: screen, summary: "2 releases · 150 MB", pinned: true, unpinned: true)
        expectFilter(.all, since: callsBeforeTap, in: library)
    }

    func testAReleaseNotOnThisIPhoneNamesTheComputerThatKeepsTheLibrary() async throws {
        let (_, screen) = try await openReleases(
            keptIn: BridgeRecordedStorage(
                location: .ownComputer(computer: "Study Mac"),
                access: nil
            )
        )
        assertRows(on: screen, summary: "2 releases · 150 MB", pinned: true, unpinned: true)
        XCTAssertNotNil(screen.find(.any(containing: "On Study Mac")))
        XCTAssertNil(screen.find(.any(containing: "In cloud")))
    }

    func testPinnedShowsThePinnedRowsAndTheirTotal() async throws {
        let (library, screen) = try await openReleases()
        let pinned = try await screen.element(.button("Pinned"))
        let callsBeforeTap = library.line.calls.all.count
        try await screen.checkWork(.filterStoragePinned) {
            try await screen.activate(pinned)
        }

        assertRows(on: screen, summary: "1 release · 100 MB", pinned: true, unpinned: false)
        expectFilter(.pinned, since: callsBeforeTap, in: library)
    }

    func testNotPinnedShowsTheOtherRowsAndTheirTotal() async throws {
        let (library, screen) = try await openReleases()
        let unpinned = try await screen.element(.button("Not pinned"))
        let callsBeforeTap = library.line.calls.all.count
        try await screen.checkWork(.filterStorageNotPinned) {
            try await screen.activate(unpinned)
        }

        assertRows(on: screen, summary: "1 release · 50 MB", pinned: false, unpinned: true)
        expectFilter(.notPinned, since: callsBeforeTap, in: library)
    }

    func testAllRestoresBothRowsAndTheirTotal() async throws {
        let (library, screen) = try await openReleases()
        try await screen.tap(.button("Pinned"))
        try await screen.untilSettled()
        XCTAssertTrue(try XCTUnwrap(screen.find(.button("Pinned"))).isSelected)
        assertRows(on: screen, summary: "1 release · 100 MB", pinned: true, unpinned: false)
        let all = try await screen.element(.button("All"))
        let callsBeforeTap = library.line.calls.all.count
        try await screen.checkWork(.filterStorageAll) {
            try await screen.activate(all)
        }

        assertRows(on: screen, summary: "2 releases · 150 MB", pinned: true, unpinned: true)
        expectFilter(.all, since: callsBeforeTap, in: library)
    }

    func testBackReturnsToStorage() async throws {
        let (library, screen) = try await openStorage()
        try await screen.tap(.button("Releases"))
        try await screen.untilSettled()
        let back = try await screen.element(.button("Storage"))
        try await screen.checkWork(.leaveStorageReleases) {
            try await screen.activate(back)
        }

        XCTAssertNotNil(screen.find(.button("Releases")))
        XCTAssertNil(screen.find(.button("Not pinned")))
        XCTAssertTrue(
            library.line.openReads.contains {
                $0.subscription.name == "DeviceStorageSubscription"
            }
        )
    }

    private static let pinnedTitle = "A Lantern Behind the Kiln"
    private static let unpinnedTitle = "The Unmarked Clay Shelf"

    private func releasesLibrary(keptIn storage: BridgeRecordedStorage? = nil) -> FakeLibrary {
        let pinned = BridgePhoneReleaseRow(
            releaseId: "pinned",
            title: Self.pinnedTitle,
            artistLine: .named("Orna Fellwick"),
            totalSize: 100_000_000,
            place: .pinned,
            cover: nil
        )
        let unpinned = BridgePhoneReleaseRow(
            releaseId: "unpinned",
            title: Self.unpinnedTitle,
            artistLine: .named("Brin Tarrowell"),
            totalSize: 50_000_000,
            place: .inCloud,
            cover: nil
        )
        return FakeLibrary(
            transfers: .init(releases: [
                .all: [pinned, unpinned], .pinned: [pinned], .notPinned: [unpinned],
            ]),
            recordedStorage: storage
        )
    }

    private func openStorage() async throws -> (FakeLibrary, HostedScreen) {
        let library = releasesLibrary()
        let limits: [BridgeCacheLimit] = [
            .init(choice: .gb1, bytes: 1_000_000_000),
            .init(choice: .gb5, bytes: 5_000_000_000),
            .init(choice: .gb10, bytes: 10_000_000_000),
            .init(choice: .gb20, bytes: 20_000_000_000),
            .init(choice: .gb50, bytes: 50_000_000_000),
        ]
        library.handle.fakeSettings.setDeviceStorage(
            BridgeDeviceStorage(
                total: 100_000_000,
                parts: [BridgeStoragePart(kind: .pinned, bytes: 100_000_000)],
                cache: 0,
                canClearCache: false,
                cacheLimit: limits[3],
                cacheLimits: limits,
                beforeReset: nil
            )
        )
        let screen = try await HostedScreen.fakeView(
            NavigationStack {
                SettingsPageScreen(page: .storage, back: Text("Settings"))
            },
            in: library,
            for: self
        )
        try await screen.untilSettled()
        return (library, screen)
    }

    private func openReleases(
        keptIn storage: BridgeRecordedStorage? = nil
    ) async throws -> (FakeLibrary, HostedScreen) {
        let library = releasesLibrary(keptIn: storage)
        let screen = try await HostedScreen.fakeView(
            IosStorageReleases(back: Text("Storage")),
            in: library,
            for: self
        )
        try await screen.untilSettled()
        return (library, screen)
    }

    private func assertRows(
        on screen: HostedScreen,
        summary: String,
        pinned: Bool,
        unpinned: Bool,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        XCTAssertNotNil(screen.find(.text(summary)), file: file, line: line)
        XCTAssertEqual(
            screen.find(.any(starting: Self.pinnedTitle)) != nil,
            pinned,
            file: file,
            line: line
        )
        XCTAssertEqual(
            screen.find(.any(starting: Self.unpinnedTitle)) != nil,
            unpinned,
            file: file,
            line: line
        )
        XCTAssertNil(screen.find(.button(starting: Self.pinnedTitle)), file: file, line: line)
        XCTAssertNil(screen.find(.button(starting: Self.unpinnedTitle)), file: file, line: line)
    }

    private func expectFilter(
        _ filter: BridgePhoneReleaseFilter,
        since start: Int,
        in library: FakeLibrary,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        let list = String(describing: BridgeTransfersList.phoneReleases(filter: filter))
        library.expectCall(
            "transfers.subscribeListCount",
            list,
            since: start,
            file: file,
            line: line
        )
        let windows = library.line.calls.all.dropFirst(start)
            .filter {
                $0.name == "transfers.subscribeListView"
            }
        XCTAssertEqual(windows.count, 1, file: file, line: line)
        XCTAssertTrue(
            windows.first?.arguments.hasPrefix("\(list), ") == true,
            file: file,
            line: line
        )
    }
}

/// The album's More menu offers the pin and unpin actions (§4.3).
@MainActor
final class AlbumPinActionsTests: HostedTestCase {
    func testPinInTheAlbumMenuQueuesItsRelease() async throws {
        let (library, screen) = try await showAlbumMenu(pinned: false)
        try await screen.checkWork(.albumPin(.pin)) {
            try await screen.tap(.button("Pin"))
        }

        XCTAssertNil(screen.find(.button("Pin")))
        library.expectCall(
            "queuePinReleases",
            String(reflecting: [FakeAlbumPage.twelveDiscs.release.id])
        )
    }

    func testUnpinInTheAlbumMenuAsksBeforeUnpinning() async throws {
        let (library, screen) = try await showAlbumMenu(pinned: true)
        try await screen.checkWork(.albumPin(.askToUnpin)) {
            try await screen.tap(.button("Unpin"))
        }

        XCTAssertNotNil(screen.find(.any(starting: "Unpin this release?")))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "unpinReleases" })
    }

    func testConfirmingUnpinUnpinsTheRelease() async throws {
        let (library, screen) = try await showAlbumMenu(pinned: true)
        try await screen.tap(.button("Unpin"))
        try await screen.untilSettled()
        let unpin = try await screen.element(.button("Unpin"))
        try await screen.checkWork(.albumPin(.unpin)) {
            try await screen.activate(unpin)
        }

        XCTAssertNil(screen.find(.any(starting: "Unpin this release?")))
        library.expectCall(
            "unpinReleases",
            String(reflecting: [FakeAlbumPage.twelveDiscs.release.id])
        )
    }

    func testConfirmingAnUnpinThatRunsOnNoReleaseSaysSo() async throws {
        let (library, screen) = try await showAlbumMenu(pinned: true)
        library.handle.fakeTransfers.storageActionsRunOnNothing.change {
            $0 = true
        }
        try await screen.tap(.button("Unpin"))
        try await screen.untilSettled()
        let unpin = try await screen.element(.button("Unpin"))
        try await screen.checkWork(.albumPin(.refuseUnpin)) {
            try await screen.activate(unpin)
        }

        XCTAssertNotNil(
            screen.find(.any(starting: "Nothing changed. This action"))
        )
        library.expectCall(
            "unpinReleases",
            String(reflecting: [FakeAlbumPage.twelveDiscs.release.id])
        )
    }

    private func showAlbumMenu(pinned: Bool) async throws -> (FakeLibrary, HostedScreen) {
        let album = FakeAlbumPage.twelveDiscs
        let releaseStorage = BridgeReleaseStorageBand(
            storageState: .inStorage(pinned: pinned),
            storageActions: [pinned ? .unpin : .pin],
            change: nil,
            transitioning: false,
            showsTransferLines: false,
            downloadStatus: nil,
            moveToThisDeviceError: nil,
            moveFailure: nil
        )
        let library = FakeLibrary(albums: [
            FakeAlbumPage(
                album: album.album,
                release: album.release,
                trackGroups: Array(album.page.trackList.trackGroups.prefix(1)),
                storage: releaseStorage
            )
        ])
        let screen = try await TransferTestLibrary.show(library, for: self)
        try await screen.tap(.button(starting: "Twelve Discs"))
        try await screen.untilSettled()
        try await screen.tap(.button("Album options"))
        return (library, screen)
    }
}
