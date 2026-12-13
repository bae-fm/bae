import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport

/// A click on the strip that pins an artist's heading in the grouped grid
/// opens that artist, in a grid hosted in a window with a UI store of its own:
/// the click reaches the strip and not a card under it.
///
/// Spec, §2.1: "When the album grid groups by artist, each group shows the
/// artist's picture and name, with no album count, and the group heading opens
/// the artist."
@MainActor
@Suite("A click on the pinned strip", .serialized)
struct PinnedHeadingClickTests {
    private struct Harness: View {
        let source: AlbumGridSource

        var body: some View {
            MacAlbumGrid(
                source: source,
                fullWidth: false,
                selection: AlbumGridSelection(),
                onPlay: { _ in },
                onAddToQueue: { _ in },
                onAddNext: { _ in },
                onDeleteAlbum: { _ in },
                state: nil,
                expansionContent: .immediate { _ in EmptyView() }
            )
            .transaction { $0.disablesAnimations = true }
            .hostedAsMainContent()
        }
    }

    @Test("opens the pinned artist")
    func opensTheArtist() async throws {
        let sections: [BridgeLibraryBrowseSection] = [
            .fixture(
                "artist-a",
                title: "Artist A",
                firstPosition: 0,
                albumCount: 203
            ),
            .fixture(
                "artist-b",
                title: "Artist B",
                firstPosition: 203,
                albumCount: 202
            ),
            .fixture(
                "artist-c",
                title: "Artist C",
                firstPosition: 405,
                albumCount: 195
            ),
        ]
        let hosted = try await HostedAlbumGrid.host(
            preloaded: true,
            sections: sections
        ) { list in
            Harness(source: AlbumGridSource(list: list, sortCriteria: []))
        }
        defer { hosted.window.close() }
        let scrollView = try #require(hosted.scrollView)
        let clip = scrollView.contentView
        // Far enough down that the first artist's heading has scrolled past.
        clip.scroll(to: NSPoint(x: 0, y: 1_500))
        scrollView.reflectScrolledClipView(clip)
        try await hosted.settle()

        let document = try #require(
            scrollView.documentView as? AlbumGridDocumentView
        )
        let strip = try #require(
            document.pinned.view.flatMap { $0.isHidden ? nil : $0 },
            "no strip is pinned"
        )
        let pinnedId = try #require(document.pinned.sectionId)
        let middle = strip.convert(
            NSPoint(x: strip.bounds.midX, y: strip.bounds.midY),
            to: nil
        )
        try HostedInput.click(at: middle, in: hosted.window)
        try await Wait.until("the artist's page to open") {
            hosted.uiStore.libraryPages.last == .person(pinnedId)
        }
    }
}
