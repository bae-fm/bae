import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The Storage page opens Releases, whose segments pass a filter to core (§4.2, §4.7).
@MainActor
final class StorageReleasesTests: XCTestCase {
    func testReleasesOpensTheReadOnlyList() async throws {
        let (library, screen) = try await openStorage()
        let releases = try await screen.element(.button("Releases"))
        try await screen.checkWork(.openStorageReleases) {
            try releases.activate(menus: screen.menus)
        }

        assertRows(on: screen, summary: "2 releases · 150 MB", pinned: true, unpinned: true)
        expectFilter(.all, in: library)
    }

    func testPinnedShowsThePinnedRowsAndTheirTotal() async throws {
        let (library, screen) = try await openReleases()
        let pinned = try await screen.element(.button("Pinned"))
        try await screen.checkWork(.filterStoragePinned) {
            try pinned.activate(menus: screen.menus)
        }

        assertRows(on: screen, summary: "1 release · 100 MB", pinned: true, unpinned: false)
        expectFilter(.pinned, in: library)
    }

    func testNotPinnedShowsTheOtherRowsAndTheirTotal() async throws {
        let (library, screen) = try await openReleases()
        let unpinned = try await screen.element(.button("Not pinned"))
        try await screen.checkWork(.filterStorageNotPinned) {
            try unpinned.activate(menus: screen.menus)
        }

        assertRows(on: screen, summary: "1 release · 50 MB", pinned: false, unpinned: true)
        expectFilter(.notPinned, in: library)
    }

    func testAllRestoresBothRowsAndTheirTotal() async throws {
        let (library, screen) = try await openReleases()
        try await screen.tap(.button("Pinned"))
        try await screen.untilSettled()
        let all = try await screen.element(.button("All"))
        try await screen.checkWork(.filterStorageAll) {
            try all.activate(menus: screen.menus)
        }

        assertRows(on: screen, summary: "2 releases · 150 MB", pinned: true, unpinned: true)
        expectFilter(.all, in: library)
    }

    func testBackReturnsToStorage() async throws {
        let (_, screen) = try await openReleases()
        let back = try await screen.element(.button("Storage"))
        try await screen.checkWork(.leaveStorageReleases) {
            try back.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(.button("Releases")))
        XCTAssertNil(screen.find(.button("Not pinned")))
    }

    private static let pinnedTitle = "A Lantern Behind the Kiln"
    private static let unpinnedTitle = "The Unmarked Clay Shelf"

    private func openStorage() async throws -> (FakeLibrary, HostedScreen) {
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
        let library = FakeLibrary(
            transfers: .init(releases: [
                .all: [pinned, unpinned], .pinned: [pinned], .notPinned: [unpinned],
            ])
        )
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
        let screen = try await TransferTestLibrary.show(library, for: self)
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Settings"))
        try await screen.tap(.button(starting: "Storage"))
        try await screen.untilSettled()
        return (library, screen)
    }

    private func openReleases() async throws -> (FakeLibrary, HostedScreen) {
        let (library, screen) = try await openStorage()
        try await screen.tap(.button("Releases"))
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
        in library: FakeLibrary,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        let counts = library.line.calls.all.filter { $0.name == "transfers.subscribeListCount" }
        XCTAssertEqual(
            counts.last?.arguments,
            String(describing: BridgeTransfersList.phoneReleases(filter: filter)),
            file: file,
            line: line
        )
    }
}

/// The album's More menu offers the pin and unpin actions (§4.3).
@MainActor
final class AlbumPinActionsTests: XCTestCase {
    func testPinInTheAlbumMenuQueuesItsRelease() async throws {
        let (library, screen) = try await showAlbumMenu(pinned: false)
        try await screen.checkWork(.pinAlbumRelease) {
            try await screen.tap(.button("Pin"))
        }

        XCTAssertNil(screen.find(.button("Pin")))
        expectCall("queuePinReleases", in: library)
    }

    func testUnpinInTheAlbumMenuAsksBeforeUnpinning() async throws {
        let (library, screen) = try await showAlbumMenu(pinned: true)
        try await screen.checkWork(.askToUnpinAlbumRelease) {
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
        try await screen.checkWork(.unpinAlbumRelease) {
            try unpin.activate(menus: screen.menus)
        }

        XCTAssertNil(screen.find(.any(starting: "Unpin this release?")))
        expectCall("unpinReleases", in: library)
    }

    private func showAlbumMenu(pinned: Bool) async throws -> (FakeLibrary, HostedScreen) {
        let album = FakeAlbumPage.twelveDiscs
        let releaseStorage = BridgeReleaseStorageBand(
            storageState: .inStorage(pinned: pinned),
            storageActions: [pinned ? .unpin : .pin],
            upload: nil,
            transitioning: false,
            unplayableLine: nil,
            showsTransferLines: false,
            downloadStatus: nil,
            moveToThisDevice: nil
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

    private func expectCall(
        _ name: String,
        in library: FakeLibrary,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == name }.map(\.arguments),
            [String(reflecting: [FakeAlbumPage.twelveDiscs.release.id])],
            file: file,
            line: line
        )
    }
}
