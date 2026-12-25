import AppKit
import Testing

@testable import AlbumGrid
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// The album grid's cards: what VoiceOver reads of them in a window of the
/// running app, and where a card cuts its title.
@MainActor
@Suite("The album grid's cards")
struct AlbumCardTests {
    @Test(
        "VoiceOver reads a tile's title, artist line and year, then its options"
    )
    func voiceOverReadsTheCard() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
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

    @Test("A grid card's title is cut where its board cuts it")
    func aGridCardTitleIsCutWhereItsBoardCutsIt() throws {
        let cutWhereTheBoardCuts = try AlbumCardTitleDrawing.draws(
            "Harbor Hall, Second Night",
            asCutTo: "Harbor Hall,…",
            direction: .leftToRight
        )
        #expect(cutWhereTheBoardCuts)
    }

    /// The grid's tiles in `window`.
    private static func tiles(in window: NSWindow) -> [MacAlbumTile] {
        guard let content = window.contentView else { return [] }
        return SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? MacAlbumTile }
    }
}
