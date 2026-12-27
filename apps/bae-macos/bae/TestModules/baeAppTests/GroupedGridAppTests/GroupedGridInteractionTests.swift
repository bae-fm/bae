import BaeKit
import CoreGraphics
import FakeCore
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person groups the album grid by artist, scrolls it and opens an artist
/// from a heading, in a window of the running app over a fake library,
/// where several artists have albums.
///
/// Spec, §2.1: grouped by artist, the grid lists an album under each artist
/// its credits show; each group carries the artist's picture and name; the
/// heading of the artist whose albums are at the top stays pinned there, and
/// the heading and the pinned strip open the artist.
@MainActor
@Suite("The album grid grouped by artist")
struct GroupedGridInteractionTests {
    @Test("Group by artist gives each artist a heading over their albums")
    func groupByArtistGivesEachArtistAHeading() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let box = try run.middle(of: "Group by artist", as: .checkBox)

            let over = try await run.overBudget(
                .libraryGrid(.groupAlbumsByArtist),
                settling: "the headings to show",
                until: { !run.headingSlots().isEmpty }
            ) {
                try run.click(at: box)
            }

            run.expectBrowse(
                .albumGrid(
                    sort: GridLibraryFixture.newestFirst,
                    groupByArtist: true
                )
            )
            #expect(
                run.calls("subscribeAlbumSections").last
                    == "\(GridLibraryFixture.newestFirst)"
            )
            #expect(try run.element(named: "Artist", as: .button) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Group by artist again shows the flat grid")
    func groupByArtistAgainShowsTheFlatGrid() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            try await run.groupByArtist()
            let box = try run.middle(of: "Group by artist", as: .checkBox)

            let over = try await run.overBudget(
                .libraryGrid(.ungroupAlbums),
                settling: "the headings to go",
                until: {
                    run.headingSlots().isEmpty
                        && run.recording.cardRows().count >= 2
                }
            ) {
                try run.click(at: box)
            }

            run.expectBrowse(
                .albumGrid(
                    sort: GridLibraryFixture.newestFirst,
                    groupByArtist: false
                )
            )
            #expect(try run.element(named: "Artist", as: .button) == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Six hundred albums in artists' groups of three, each a row of its
    /// own under its heading: an album stands far further down the grouped
    /// grid than the flat one.
    private static func longLibrary() -> FakeAppHandle {
        FakeAppHandle(
            albumRows: HostedAlbumGrid.appearances(grouped: false),
            albumSections: (0..<200)
                .map {
                    .fixture(
                        "artist-\($0)",
                        title: "Artist \($0)",
                        firstPosition: UInt64($0 * 3),
                        albumCount: 3
                    )
                },
            pagesAlbumGrid: true
        )
    }

    @Test("Group by artist after a jump keeps the album on top where it is")
    func groupByArtistAfterAJumpKeepsTheTopAlbum() async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: Self.longLibrary()
        ) { run in
            // Past every row the list has read, as a drag of the scroll
            // bar's thumb goes. The settle then hands on the rows there.
            try await run.scroll(by: 20_000)
            try await run.settled("the rows the scroll reached to load") {
                run.recording.cardRows().count >= 2
            }
            let before = try #require(run.recording.passes().last)
            let top = try #require(GridMotionChecks.topCard(before))
            let box = try run.middle(of: "Group by artist", as: .checkBox)

            let (change, over) = try await run.change(
                counting: .libraryGrid(.groupAlbumsByArtist),
                settling: "the headings to show",
                until: { !run.headingSlots().isEmpty }
            ) {
                try run.click(at: box)
            }

            let moved = bridgeMotionHeldItemStays(
                frames: change.passes.frames.map(\.view),
                held: before.cardName(ofSlot: top.key),
                before: before.frame.view,
                after: before.frame.view
            )
            #expect(moved.isEmpty, "\(moved.prefix(4).joined(separator: "\n"))")
            run.expectBrowse(
                .albumGrid(
                    sort: GridLibraryFixture.newestFirst,
                    groupByArtist: true
                )
            )
            #expect(
                run.calls("subscribeAlbumSections").last
                    == "\(GridLibraryFixture.newestFirst)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A scroll of the grouped grid pins the artist's heading")
    func scrollPinsTheArtistsHeading() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            try await run.groupByArtist()

            let over = try await run.overBudget(
                .libraryGrid(.scrollGroupedAlbumGrid),
                settling: "the strip to show",
                until: { run.recording.passes().last?.pinned != nil }
            ) {
                try await run.scroll(by: 300)
            }

            let pass = try #require(run.recording.passes().last)
            let strip = try #require(pass.pinned)
            #expect(abs(strip.minY - pass.visible.minY) <= 3)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on an artist's heading opens the artist")
    func headingOpensTheArtist() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let uiStore = run.target.uiStore
            try await run.groupByArtist()
            // The first artist has more albums than their page shows.
            let heading = try run.middle(of: "Artist")

            let over = try await run.overBudget(
                .personAndWorkPages(.openArtistFromGridHeading),
                settling: "the artist's page to open",
                until: { !uiStore.libraryPages.isEmpty }
            ) {
                try run.click(at: heading)
            }

            #expect(run.calls("personHead.setId") == ["person-artist"])
            try run.expectPage(of: "Artist")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on the pinned strip opens its artist")
    func pinnedStripOpensTheArtist() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let uiStore = run.target.uiStore
            try await run.groupByArtist()
            // The first artist's heading scrolls off and their strip pins.
            try await run.scroll(by: 300)
            try await run.settled("the strip to show") {
                run.recording.passes().last?.pinned != nil
            }
            let strip = try #require(run.recording.passes().last?.pinned)
            let point = CGPoint(x: strip.midX, y: strip.midY)

            let over = try await run.overBudget(
                .personAndWorkPages(.openArtistFromPinnedStrip),
                settling: "the artist's page to open",
                until: { !uiStore.libraryPages.isEmpty }
            ) {
                try run.click(at: point)
            }

            #expect(run.calls("personHead.setId") == ["person-artist"])
            try run.expectPage(of: "Artist")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
