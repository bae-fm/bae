import AppKit
import BaeKit
import BaeKitServices
import Observation
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

@MainActor
@Suite("MacAlbumGrid after a jump to rows not read yet", .serialized)
struct AlbumGridThumbDragTests {
    /// The list the library shows.
    @MainActor
    @Observable
    final class Stage {
        var list: AlbumList?
    }

    private struct Harness: View {
        let stage: Stage
        let first: AlbumList

        var body: some View {
            MacAlbumGrid(
                source: AlbumGridSource(
                    list: stage.list ?? first,
                    sortCriteria: []
                ),
                fullWidth: false,
                selection: AlbumGridSelection(),
                onPlay: { _ in },
                onAddToQueue: { _ in },
                onAddNext: { _ in },
                onDeleteAlbum: { _ in },
                expansionContent: { _, _ in EmptyView() }
            )
            .transaction { $0.disablesAnimations = true }
            .hostedAsMainContent()
        }
    }

    /// The library's six hundred albums in artists' groups of three, each a
    /// row of its own under its heading: an album stands far further down the
    /// grouped grid than the flat one.
    private static let sections: [BridgeLibraryBrowseSection] = (0..<200)
        .map {
            .fixture(
                "artist-\($0)",
                title: "Artist \($0)",
                firstPosition: UInt64($0 * 3),
                albumCount: 3
            )
        }

    @Test("a regroup keeps the album on top where it is")
    func regroupKeepsTopAlbum() async throws {
        let stage = Stage()
        var hostedList: AlbumList?
        let hosted = try await HostedAlbumGrid.host(
            preloaded: false,
            sections: Self.sections
        ) { list in
            hostedList = list
            return Harness(stage: stage, first: list)
        }
        defer { hosted.window.close() }
        let grouped = try #require(hostedList)
        let scrollView = try #require(hosted.scrollView)
        let document = try #require(
            scrollView.documentView as? AlbumGridDocumentView
        )

        // Where the person lets the scroll bar's thumb go.
        scrollView.contentView.scroll(to: NSPoint(x: 0, y: 30000))
        scrollView.reflectScrolledClipView(scrollView.contentView)
        guard
            case .placeholder(let position, let sectionId) =
                document.viewport?.anchor?.shows
        else {
            Issue.record("The row on top had loaded before the scroll")
            return
        }
        try await hosted.settle("the rows under the thumb to load") {
            grouped.row(at: position) != nil
        }
        let albumId = HostedAlbumGrid.albums[position].id
        /// The album card's top below the top of the visible area.
        func cardTop(_ id: AlbumGridCell.Identity) throws -> CGFloat {
            let card = try #require(
                document.slots[id]?.view,
                "no card in view for \(id)"
            )
            return card.frame.minY - scrollView.contentView.bounds.minY
        }
        let before = try cardTop(.album(albumId, sectionId: sectionId))

        // The same albums in the same order, ungrouped.
        stage.list = await HostedAlbumGrid.list(
            over: HostedAlbumGrid.appearances(grouped: false)
        )
        try await hosted.settle("the grid to draw the flat list") {
            document.builtIds.contains {
                if case .album(_, nil) = $0 { return true }
                return false
            }
        }

        #expect(abs(try cardTop(.album(albumId)) - before) < 1)
    }
}
