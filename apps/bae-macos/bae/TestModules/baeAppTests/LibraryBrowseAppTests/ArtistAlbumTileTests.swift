import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The album tiles of a person's page: what a tile does when the person
/// clicks it, how many stand in a row, and when their covers decode.
@MainActor
@Suite("A person page's album tiles")
struct ArtistAlbumTileTests {
    @Test("Columns and the widest tile follow the row's width")
    func columnsAndWidestTileFollowTheWidth() {
        // Five tiles of 140 points and four gaps take 748 points.
        #expect(MacArtistAlbumGrid.columns(in: 747) == 4)
        #expect(MacArtistAlbumGrid.widestTile(columns: 4) == 178)
        #expect(MacArtistAlbumGrid.columns(in: 749) == 5)
        #expect(MacArtistAlbumGrid.widestTile(columns: 5) == 170.4)
        #expect(MacArtistAlbumGrid.columns(in: 100) == 1)
        #expect(MacArtistAlbumGrid.widestTile(columns: 1) == 292)
    }

    @Test("Retry on a failed cover reads it again and opens no album")
    func aFailedCoverRetriesWithoutOpeningTheAlbum() async throws {
        let handle = PeopleWindow.handle()
        handle.seedLibraryImageFailure(
            BridgeError.Diagnostic(category: .databaseBusy, detail: "busy")
        )
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.settled("the artists to show") {
                try run.element(named: "Artist", as: .button) != nil
            }
            try await run.pickPerson("Artist", showing: "Albums")
            let node = try #require(
                try run.element(startingWith: "Album 00", as: .button)
            )
            let name = try #require(
                node.names.first { $0.hasPrefix("Album 00") }
            )
            let help = {
                try AccessibilityTree.help(
                    of: run.window,
                    roles: [kAXButtonRole],
                    named: name
                )
            }
            let offer = "Could not load the image. Click to try again."
            #expect(try help() == [offer])
            let tile = run.frame(of: node)
            handle.seedLibraryImageFailure(nil)
            let before = Self.coverReads(run).count

            // The tile reads as one button, so the retry takes a click on
            // the cover, the square at the tile's top.
            let over = try await run.overBudget(
                .personAndWorkPages(.retryTileCover)
            ) {
                try run.click(
                    at: CGPoint(x: tile.midX, y: tile.minY + tile.width / 2)
                )
            }

            #expect(Self.coverReads(run).count == before + 1)
            #expect(try help() != [offer])
            #expect(run.target.uiStore.selectedAlbumId == nil)
            #expect(run.target.uiStore.libraryBrowserMode == .artists)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A tile that says Not on this device opens its album")
    func anUnplayableTileStillRunsItsAction() async throws {
        let handle = PeopleWindow.handle(change: { people in
            people.persons[0].albums[.albums] =
                people.persons[0].albums[.albums]?
                .map { entry in
                    var entry = entry
                    entry.primaryReleaseUnplayable =
                        entry.album.title == "Album 01"
                    return entry
                }
        })
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.settled("the artists to show") {
                try run.element(named: "Artist", as: .button) != nil
            }
            try await run.pickPerson("Artist", showing: "Albums")
            let tile = try #require(
                try run.element(startingWith: "Album 01", as: .button)
            )
            let name = try #require(
                tile.names.first { $0.hasPrefix("Album 01") }
            )
            #expect(
                try AccessibilityTree.help(
                    of: run.window,
                    roles: [kAXButtonRole],
                    named: name
                ) == ["Not on this device"]
            )
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .personAndWorkPages(.openAlbumFromPersonPage),
                settling: "the album to open",
                until: { uiStore.selectedAlbumId != nil }
            ) {
                try run.pressElement { $0 == name }
            }

            #expect(
                try run.lists("Album 01 Track 1"),
                "the window shows \(run.shownWords())"
            )
            #expect(run.calls("albumHead.setId") == ["album-1"])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A resize that keeps the column count decodes no cover again")
    func aResizeWithinOneColumnCountDecodesNoCoverAgain() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            // Above 1240 points the library's column stops growing, so the
            // drags below start under it.
            try await HostedResize.narrow(run.window, steps: 1, stride: 180)
            try await run.settled()
            let shown = try Self.tiles(run)
            let before = Self.coverReads(run)

            let within = try await run.overBudget(
                .personAndWorkPages(.resizePersonPage)
            ) {
                try await HostedResize.narrow(run.window, steps: 1, stride: 20)
            }

            let narrowed = try Self.tiles(run)
            #expect(narrowed.width < shown.width)
            #expect(Self.coverReads(run) == before)

            let across = try await run.overBudget(
                .personAndWorkPages(.resizePersonPageAcrossColumns)
            ) {
                try await HostedResize.narrow(run.window, steps: 1, stride: 20)
            }

            // A column left the row, so each tile grew.
            let fewer = try Self.tiles(run)
            #expect(fewer.width > narrowed.width)
            let decoded = Self.coverReads(run).dropFirst(before.count)
            #expect(decoded.count == fewer.count, "\(decoded)")
            #expect(Set(decoded).count == decoded.count, "\(decoded)")
            #expect(within.isEmpty, "\(within.joined(separator: "\n"))")
            #expect(across.isEmpty, "\(across.joined(separator: "\n"))")
        }
    }

    /// The reads of covers' bytes, each with its cover and decode size.
    private static func coverReads(_ run: HarnessWindow) -> [String] {
        run.calls("fetchLibraryImageBytes").filter { $0.contains("cover") }
    }

    /// How many album tiles the page lists, and the first's width.
    private static func tiles(_ run: HarnessWindow) throws
        -> (count: Int, width: Double)
    {
        let tiles = try run.elements(of: .button)
            .filter { node in
                node.names.contains { $0.hasPrefix("Album ") }
            }
        return (tiles.count, try #require(tiles.first).width)
    }
}
