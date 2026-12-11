import AppKit
import Testing

@testable import AlbumGrid
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The album grid's cards, as the person clicks them and as VoiceOver reads
/// them, in a window of the running app.
@MainActor
@Suite("The album grid's cards")
struct AlbumCardTests {
    @Test("Cmd-click picks a tile, and tints only that tile")
    func commandClickPicks() async throws {
        try await GridWindow.open(.landscape) { run in
            let top = try Self.topRow(run)
            let ids = run.recording.albumIds()
            let first = try #require(ids[top[0]])
            let selection = run.target.libraryBrowseSession.albumSelection
            let before = TileWork(run.recorder)

            try await run.click(card: top[0], modifiers: .command)
            try await Wait.until("the first tile to be picked") {
                selection.selectedIds == [first]
            }
            try await Wait.until("the first tile to show its tint") {
                Self.tinted(in: run.window) == [top[0]]
            }
            TileWork(run.recorder).expect(since: before, tints: 1)
        }
    }

    @Test("Shift-click picks the tiles between, and tints only those")
    func shiftClickPicksTheTilesBetween() async throws {
        try await GridWindow.open(.landscape) { run in
            let top = try Self.topRow(run)
            let ids = run.recording.albumIds()
            let first = try #require(ids[top[0]])
            let second = try #require(ids[top[1]])
            let third = try #require(ids[top[2]])
            let selection = run.target.libraryBrowseSession.albumSelection
            selection.setSelected(first, selected: true)
            try await Wait.until("the first tile to show its tint") {
                Self.tinted(in: run.window) == [top[0]]
            }
            let before = TileWork(run.recorder)

            // Core reads the albums between the two tiles.
            try await run.click(card: top[2], modifiers: .shift)
            try await Wait.until("the three tiles to be picked") {
                selection.selectedIds == [first, second, third]
            }
            try await Wait.until("the three tiles to show their tint") {
                Self.tinted(in: run.window) == Set(top[0...2])
            }
            TileWork(run.recorder).expect(since: before, tints: 2)
        }
    }

    @Test("Cmd-click unpicks a picked tile, and takes only its tint away")
    func commandClickUnpicks() async throws {
        try await GridWindow.open(.landscape) { run in
            let top = try Self.topRow(run)
            let ids = run.recording.albumIds()
            let first = try #require(ids[top[0]])
            let second = try #require(ids[top[1]])
            let selection = run.target.libraryBrowseSession.albumSelection
            selection.setSelected(first, selected: true)
            selection.setSelected(second, selected: true)
            try await Wait.until("the two tiles to show their tint") {
                Self.tinted(in: run.window) == [top[0], top[1]]
            }
            let before = TileWork(run.recorder)

            try await run.click(card: top[1], modifiers: .command)
            try await Wait.until("the second tile to be unpicked") {
                selection.selectedIds == [first]
            }
            try await Wait.until("the second tile to lose its tint") {
                Self.tinted(in: run.window) == [top[0]]
            }
            TileWork(run.recorder).expect(since: before, tints: 1)
        }
    }

    @Test(
        "VoiceOver reads a tile's title, artist line and year, then its options"
    )
    func voiceOverReadsTheCard() async throws {
        try await GridWindow.open(.landscape) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            let tile = try #require(
                Self.tiles(in: run.window).first { $0.props.title == title }
            )
            let props = tile.props
            let tree = try AccessibilityTree.read(
                of: run.window,
                subject: "the grid's window"
            )
            let words = try #require(
                tree.nodes.firstIndex { $0.textWords == title },
                "no element reads \(title)"
            )
            let group = try #require(tree.nodes[words].parent)
            #expect(
                tree.nodes[group].role == NSAccessibility.Role.group.rawValue
            )
            let read = tree.nodes.filter { $0.parent == group }
                .map { $0.textWords ?? "\($0.role) \($0.description ?? "")" }
            let expected =
                [props.title, props.artist, props.year.map(String.init)]
                .compactMap { $0 }
                + ["\(NSAccessibility.Role.button.rawValue) Album options"]
            #expect(read == expected)
        }
    }

    /// The titles of the top row's first three tiles.
    private static func topRow(_ run: GridWindow) throws -> [String] {
        let top = try #require(run.recording.cardRows().first)
        try #require(top.count >= 3, "the top row holds \(top.count) tiles")
        return top.prefix(3).map(\.title)
    }

    /// The grid's tiles in `window`.
    private static func tiles(in window: NSWindow) -> [MacAlbumTile] {
        guard let content = window.contentView else { return [] }
        return SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? MacAlbumTile }
    }

    /// The titles of the albums whose tiles show the selection's tint.
    private static func tinted(in window: NSWindow) -> Set<String> {
        Set(
            tiles(in: window)
                .filter { $0.tint.opacity == 1 }
                .map(\.props.title)
        )
    }
}

/// How many times the grid's tiles have taken new content, and entered or
/// left the selection.
@MainActor
private struct TileWork {
    let contents: Int
    let tints: Int

    init(_ recorder: MotionRecorder) {
        contents = recorder.count(of: .cardContent)
        tints = recorder.count(of: .cardTint)
    }

    /// A click that changes the selection gives no tile new content, and
    /// changes the tint of the `tints` tiles it picks or unpicks alone.
    func expect(since before: Self, tints: Int) {
        #expect(contents - before.contents == 0)
        #expect(self.tints - before.tints == tints)
    }
}
