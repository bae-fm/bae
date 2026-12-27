import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The rows of an album page's track list over a fake core: the pointer
/// fills one, a reveal flashes one, the page builds the rows it shows and
/// keeps them, and a place that names no row shows a failure. Each
/// interaction checks each view's work against its budget.
///
/// Spec, §2.1: a row fills once the pointer has rested on it for 50 ms; §2.4:
/// the row of the track the page opened at flashes.
@MainActor
@Suite("The rows of an album's page", .serialized)
struct AlbumPageRowTests {
    @Test("A row fills once the pointer has rested on it for 50 ms")
    func aHoverFillsTheRowAfter50MsAndNotBefore() async throws {
        let clock = ManualClock()
        try await PageAlbum.open(debounceClock: clock) { run in
            let row = try run.trackRow(PageAlbum.tracks[1])
            var over = try await run.overBudget(.albumDetail(.passOverTrackRow))
            {
                let begun = clock.sleepsBegun
                try HostedInput.hover(
                    at: row.point,
                    in: row.view,
                    of: run.window
                )
                try await clock.untilSleeps(begun: begun + 1)
                // The pointer leaves as the 50 ms end, with no await between,
                // so the row's wait resumes once the pointer has left.
                clock.advance(by: .milliseconds(50))
                try HostedInput.leave(row.view, of: run.window)
            }
            #expect(try run.button(named: "Play", in: row) == nil)

            let begun = clock.sleepsBegun
            try HostedInput.hover(at: row.point, in: row.view, of: run.window)
            try await clock.untilSleeps(begun: begun + 1)
            clock.advance(by: .milliseconds(49))
            try await run.settled()
            #expect(try run.button(named: "Play", in: row) == nil)
            over += try await run.overBudget(.albumDetail(.restOnTrackRow)) {
                clock.advance(by: .milliseconds(1))
            }
            #expect(try run.button(named: "Play", in: row) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A shorter track list whose revealed place names no row says so",
        AppHost.foreground
    )
    func aLaterAnswerWhosePlaceNamesNoRowShowsAFailure() async throws {
        try await PageAlbum.open(pages: Self.revealing(row: 90)) { run in
            let albums = try #require(run.app.handle.albumArea)
            #expect(run.window.attachedSheet == nil)
            let shorter = PageAlbum.releases {
                $0.listTracks(4)
                $0.trackList.revealedPlace = Self.place(row: 90)
            }
            let over = try await run.overBudget(.albumDetail(.shortenTrackList))
            {
                albums.replacePages(of: PageAlbum.albumId, with: shorter)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            try await run.closeAlert(saying: "column 1, row 90")
        }
    }

    @Test("A wider or narrower window builds no row again")
    func aResizeBuildsNoRowAgain() async throws {
        try await PageAlbum.open(pages: Self.longSide()) { run in
            let built = try Self.identities(in: run.window)
            let row = try run.trackRow("Track Title 1").view
            let wide = row.frame.width
            var over = try await run.overBudget(.albumDetail(.resizeAlbumPage))
            {
                run.window.setContentSize(NSSize(width: 1_000, height: 900))
            }
            #expect(row.frame.width < wide)
            #expect(try Self.identities(in: run.window) == built)
            over += try await run.overBudget(.albumDetail(.resizeAlbumPage)) {
                run.window.setContentSize(NSSize(width: 1_400, height: 900))
            }
            #expect(row.frame.width == wide)
            #expect(try Self.identities(in: run.window) == built)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A page that opens at a place outside its column says so",
        AppHost.foreground
    )
    func aRevealedPlaceOutsideTheColumnShowsAFailure() async throws {
        try await PageAlbum.open(pages: Self.revealing(row: 100)) { run in
            try await run.closeAlert(saying: "column 1, row 100")
        }
    }

    @Test("The row a reveal shows takes a tint that fades out")
    func aRevealsFlashTintsTheRowAndFadesOut() async throws {
        try await PageAlbum.open { run in
            let flashed = try Self.flashFill(run, of: PageAlbum.tracks[1])
            let other = try Self.flashFill(run, of: PageAlbum.tracks[2])
            #expect(flashed.animationKeys() == nil)
            #expect(flashed.opacity == 0)
            let over = try await run.overBudget(.albumDetail(.flashTrackRow)) {
                run.target.uiStore.flashTrack(PageAlbum.trackId(1))
            }
            let fade = try #require(
                flashed.animation(forKey: "fade") as? CABasicAnimation
            )
            #expect(fade.keyPath == "opacity")
            #expect(fade.fromValue as? Double == ThemeOpacity.tintStrong)
            #expect(fade.toValue as? Int == 0)
            #expect(fade.duration == 3)
            #expect(other.animationKeys() == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A scroll builds the rows it lacks, and a scroll back builds none")
    func aScrollOfALongSideBuildsTheRowsItLacksAndNoBuiltOne() async throws {
        try await WindowAlbum.open(edit: Self.listLongSide) { run, _ in
            try await run.openPage(of: PageAlbum.title)
            let top = try Self.identities(in: run.window)
            var over = try await run.overBudget(.albumDetail(.scrollAlbumPage))
            {
                try await run.scrollWheel(by: 1_200)
            }
            let down = try Self.identities(in: run.window)
            #expect(down.isStrictSuperset(of: top))
            over += try await run.overBudget(.albumDetail(.scrollAlbumPage)) {
                try await run.scrollWheel(by: -1_200)
            }
            #expect(try Self.identities(in: run.window) == down)
            over += try await run.overBudget(.albumDetail(.scrollAlbumPage)) {
                try await run.scrollWheel(by: 1_200)
            }
            #expect(try Self.identities(in: run.window) == down)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Lists a side of 200 tracks, two columns of 100 rows.
    private static func listLongSide(_ answers: inout PageAlbum.Answers) {
        answers.listTracks(200)
    }

    /// The album's page with the long side.
    private static func longSide() -> [FakeAlbumPage] {
        PageAlbum.releases(edit: listLongSide)
    }

    /// The long side's page, opened at row `row` of its second column.
    private static func revealing(row: UInt32) -> [FakeAlbumPage] {
        PageAlbum.releases {
            listLongSide(&$0)
            $0.trackList.revealedPlace = place(row: row)
        }
    }

    private static func place(row: UInt32) -> BridgeRevealedTrackPlace {
        BridgeRevealedTrackPlace(itemIndex: 0, group: 0, column: 1, row: row)
    }

    /// The rows the page in `window` has built, by identity.
    private static func identities(in window: NSWindow) throws
        -> Set<ObjectIdentifier>
    {
        Set(try TrackRows.built(in: window).map(ObjectIdentifier.init))
    }

    /// The layer that a flash tints in the row of the track titled `title`.
    private static func flashFill(_ run: HarnessWindow, of title: String)
        throws -> CALayer
    {
        let row = try run.trackRow(title).view
        let fill = try #require(
            SnapshotTestSupport.descendants(of: row)
                .first { TrackRows.typeName($0) == "FlashFillNSView" }
        )
        return try #require(fill.layer?.sublayers?.first)
    }
}
