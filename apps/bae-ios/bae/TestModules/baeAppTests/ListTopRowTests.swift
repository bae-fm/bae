import BaeKit
import BaeKitStore
import FakeCore
import IosStorage
import SwiftUI
import XCTest

@testable import IosLibrary
@testable import baeAppTestSupport

/// Each long list keeps the row at its top on screen where it was as rows come
/// above the rows on screen.
///
/// Spec, §9.2, *Long lists*.
final class ListTopRowTests: HostedTestCase {
    @MainActor
    func testASyncThatAddsFiveScreensAboveLeavesTheTopRowInPlace() async throws {
        let names = Recorded(Self.numbered("Artist", 200))
        let (library, screen) = try await peopleList(.artists, names: names, showing: "Artist 000")
        try await screen.scroll(1000)
        try await screen.untilSettled("the list to scroll")
        let before = try lastReport(of: library)
        let added = 5 * (before.last - before.first + 1)

        try await assertStays("Artist 018", on: screen) {
            names.change { $0 = Self.numbered("Added", Int(added)) + $0 }
            try rerunListReads(of: library)
        }

        XCTAssertEqual(
            try lastReport(of: library),
            BridgeRowsOnScreen(
                first: before.first + added,
                last: before.last + added,
                keepsTopRow: true
            )
        )
    }

    @MainActor
    func testAComposerThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        let names = Recorded(Self.numbered("Composer", 100))
        let (library, screen) = try await peopleList(
            .composers,
            names: names,
            showing: "Composer 000"
        )
        try await screen.scroll(1000)

        try await assertStays("Composer 018", on: screen) {
            names.change { $0 = ["Added"] + $0 }
            try rerunListReads(of: library)
        }
    }

    @MainActor
    func testAPersonTheMergeFinderFindsAboveLeavesTheTopRowInPlace() async throws {
        let candidates = Self.numbered("Person", 60).map(Self.candidate)
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [],
                people: FakePeopleState(persons: [], mergeCandidates: candidates)
            )
        )
        let screen = try await HostedScreen.fakeSheet(
            PersonMergeSheet(personId: "kept", name: "Kept"),
            in: library,
            for: self
        )
        try await screen.untilSettled("the merge finder to list its people") {
            screen.find(.button(containing: "Person 000")) != nil
        }
        try await screen.scroll(600)

        try await assertStays("Person 012", on: screen) {
            library.handle.fakePeople.publishMergeCandidates(
                [Self.candidate("Added")] + candidates,
                personId: "kept",
                for: ""
            )
        }
    }

    @MainActor
    func testAnAlbumThatArrivesAboveOnAPersonsPageLeavesTheTopRowInPlace() async throws {
        let albums = Self.numbered("Album", 60).map(Self.appearance)
        let library = Self.libraryWithPerson(albums: albums)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .artist(id: "kept"),
            showing: .button(containing: "Album 000"),
            for: self
        )

        try await assertStays("Album 000", on: screen) {
            library.handle.fakePeople.publishPersonSection(
                [Self.appearance("Added")] + albums,
                of: .albums,
                personId: "kept"
            )
        }

        // The section draws its first rows alone, so it asks core to follow
        // none of them, and draws the one that arrived.
        XCTAssertNotNil(screen.find(.any(containing: "Added")))
        XCTAssertEqual(
            library.line.calls.all.filter {
                $0.name == "peopleList.setVisible" && $0.arguments.hasSuffix("keeps")
            },
            []
        )
    }

    @MainActor
    func testAnAlbumThatArrivesAboveInAWholeSectionLeavesTheTopRowInPlace() async throws {
        let albums = Self.numbered("Album", 60).map(Self.appearance)
        let library = Self.libraryWithPerson(albums: albums)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .personSection(personId: "kept", kind: .albums),
            showing: .button(containing: "Album 000"),
            for: self
        )
        try await screen.scroll(1000)

        try await assertStays("Album 018", on: screen) {
            library.handle.fakePeople.publishPersonSection(
                [Self.appearance("Added")] + albums,
                of: .albums,
                personId: "kept"
            )
        }
    }

    @MainActor
    func testAReleaseThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        let releases = Self.numbered("Release", 100).map(Self.release)
        let library = FakeLibrary(transfers: .init(releases: [.all: releases]))
        let screen = try await HostedScreen.fakeView(
            IosStorageReleases(back: Text("Storage")),
            in: library,
            for: self
        )
        try await screen.untilSettled("Releases to list its releases") {
            screen.find(.any(containing: "Release 000")) != nil
        }
        try await screen.scroll(1000)

        try await assertStays("Release 018", on: screen) {
            library.handle.fakeTransfers.owePhoneReleaseRows(
                [Self.release("Added")] + releases,
                filter: .all
            )
        }
    }

    @MainActor
    func testAPinThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        let pins = Self.numbered("Pin", 100).map(Self.pin)
        let library = FakeLibrary(
            transfers: .init(
                downloads: pins,
                downloadCounts: BridgeDownloadCounts(
                    total: BridgeDownloadProgress(queued: 100, active: 0, failed: 0),
                    hasEntries: true,
                    hasFailures: false,
                    wait: nil,
                    paused: false
                )
            )
        )
        let screen = try await HostedScreen.fakeView(
            IosStoragePinning(back: Text("Albums")),
            in: library,
            for: self
        )
        try await screen.untilSettled("Pinning to list its queue") {
            screen.find(.any(containing: "Pin 000")) != nil
        }
        try await screen.scroll(1000)

        try await assertStays("Pin 018", on: screen) {
            library.handle.fakeTransfers.oweDownloadRows([Self.pin("Added")] + pins)
        }
    }

    /// Runs `change` and checks that the row of `name` stands where it stood.
    @MainActor
    private func assertStays(
        _ name: String,
        on screen: HostedScreen,
        _ change: () throws -> Void,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        try await screen.untilSettled("the list to scroll")
        let before = try await screen.element(.any(containing: name)).frame
        try change()
        try await screen.untilSettled("the list to take the new rows")
        let after = try XCTUnwrap(
            screen.find(.any(containing: name)),
            "\(name) left the screen",
            file: file,
            line: line
        )
        .frame
        XCTAssertEqual(after.minY, before.minY, accuracy: 0.5, file: file, line: line)
    }

    /// The library's `view` over the people `names` names, which a change of
    /// them and `rerunListReads` publishes, once it shows `first`.
    @MainActor
    private func peopleList(
        _ view: LibraryView,
        names: Recorded<[String]>,
        showing first: String
    ) async throws -> (FakeLibrary, HostedScreen) {
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [],
                browseRows: { list in
                    switch list {
                    case .albumGrid: .albums(rows: [])
                    case .artists: .artists(rows: names.value.map(Self.artist))
                    case .composers: .composers(rows: names.value.map(Self.composer))
                    }
                },
                albumChange: .list
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            on: view,
            showing: .button(containing: first),
            for: self
        )
        return (library, screen)
    }

    /// Publishes the artists and composers lists' rows as they are now.
    @MainActor
    private func rerunListReads(of library: FakeLibrary) throws {
        try XCTUnwrap(library.handle.albums() as? FakeAlbums).rerunListReads()
    }

    /// The rows on screen as the artists or composers list last reported them.
    @MainActor
    private func lastReport(of library: FakeLibrary) throws -> BridgeRowsOnScreen {
        let call = try XCTUnwrap(
            library.line.calls.all.last { $0.name == "listView.setVisible" }
        )
        let parts = call.arguments.components(separatedBy: ", ")
        return BridgeRowsOnScreen(
            first: try XCTUnwrap(UInt64(parts[0])),
            last: try XCTUnwrap(UInt64(parts[1])),
            keepsTopRow: parts.last == "keeps"
        )
    }
}

/// The rows the tests give their lists.
extension ListTopRowTests {
    private static func numbered(_ name: String, _ count: Int) -> [String] {
        (0..<count).map { String(format: "\(name) %03d", $0) }
    }

    nonisolated private static func artist(_ name: String) -> BridgeArtistSummary {
        BridgeArtistSummary(
            personId: name,
            name: name,
            countLine: BridgeCountLabel(key: "core.library.album_count", count: 2),
            image: nil
        )
    }

    nonisolated private static func composer(_ name: String) -> BridgeComposerSummary {
        BridgeComposerSummary(
            personId: name,
            name: name,
            countLine: BridgeCountLabel(key: "core.library.work_count", count: 2),
            image: nil
        )
    }

    /// A library with one person, whose page a phone cuts to two of `albums`
    /// over five of its members, so the page is taller than the screen.
    @MainActor
    private static func libraryWithPerson(albums: [BridgeAlbumAppearance]) -> FakeLibrary {
        let members = numbered("Member", 5)
            .map {
                BridgePersonMember(personId: $0, name: $0, picture: nil, instruments: [])
            }
        let person = FakePerson(
            head: BridgePersonHead(
                personId: "kept",
                name: "Kept",
                picture: nil,
                alsoKnownAs: [],
                linked: [],
                unlinked: []
            ),
            sections: [
                BridgePersonSection(
                    kind: .albums,
                    count: UInt64(albums.count),
                    shown: 2,
                    showsSeeAll: true
                ),
                BridgePersonSection(kind: .members, count: 5, shown: 5, showsSeeAll: false),
                BridgePersonSection(kind: .memberOf, count: 5, shown: 5, showsSeeAll: false),
            ],
            albums: [.albums: albums],
            members: [.members: members, .memberOf: members]
        )
        return FakeLibrary(
            handle: FakeAppHandle(albumRows: [], people: FakePeopleState(persons: [person]))
        )
    }

    private static func candidate(_ name: String) -> BridgeMergeCandidate {
        BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingPerson(
                    personId: name,
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: nil,
                matchedOtherName: nil,
                says: nil
            ),
            sections: [.members]
        )
    }

    private static func appearance(_ name: String) -> BridgeAlbumAppearance {
        var appearance = FakeAlbumPage.twelveDiscs.appearance
        appearance.album.id = name
        appearance.album.title = name
        return appearance
    }

    private static func release(_ name: String) -> BridgePhoneReleaseRow {
        BridgePhoneReleaseRow(
            releaseId: name,
            title: name,
            artistLine: .named("Orna Fellwick"),
            totalSize: 50_000_000,
            place: .inCloud,
            cover: nil
        )
    }

    private static func pin(_ name: String) -> BridgeDownloadOp {
        BridgeDownloadOp(
            releaseId: name,
            kind: .pin,
            fileCount: 4,
            totalSize: 120_000_000,
            release: BridgeQueuedRelease(title: name),
            createdAt: 1,
            state: .queued
        )
    }
}
