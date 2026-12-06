import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The person switches the Library between its views, in a window of the
/// running app over a library of eighty artists and eighty composers. The
/// artists list returns at the offset it was left at, with the heading
/// collapsed as that offset collapses it, and the composers list, opened for
/// the first time, starts at its top with the heading expanded.
///
/// A view's own menu switches views with `setLibraryBrowserMode`, which the
/// tests call as the menu's items do.
///
/// Spec, §1, *Browsing*: "Each of the library's views, albums, artists and
/// composers, keeps its own scroll when the person switches views and comes
/// back […] The heading over a view always matches that view's scroll, and is
/// expanded over a view at its top."
@MainActor
@Suite("Switching the Library's views")
struct LibraryModeScrollTests {
    private static let size = NSSize(width: 1200, height: 900)

    private static func people(_ kind: String) -> [String] {
        (0..<80).map { "\(kind) \($0)" }
    }

    private static func artists() -> [BridgeArtistSummary] {
        people("Artist")
            .map { name in
                BridgeArtistSummary(
                    personId: name,
                    name: name,
                    countLine: BridgeCountLabel(
                        key: "core.library.album_count",
                        count: 1
                    ),
                    image: nil
                )
            }
    }

    private static func composers() -> [BridgeComposerSummary] {
        people("Composer")
            .map { name in
                BridgeComposerSummary(
                    personId: name,
                    name: name,
                    countLine: BridgeCountLabel(
                        key: "core.library.work_count",
                        count: 1
                    ),
                    linkedReleaseCount: 1,
                    image: nil
                )
            }
    }

    /// What the library's composers read answers.
    enum ComposersRead: CaseIterable {
        case listed
        case empty
        case unreadable
    }

    private static func library(composers read: ComposersRead = .listed)
        -> Library
    {
        let albums = HostedAlbumGrid.albums.map {
            BridgeAlbumAppearance(
                album: $0,
                primaryReleaseUnplayable: false,
                displayArtistLine: $0.artistLine
            )
        }
        let artists = Self.artists()
        let composers = Self.composers()
        return Library(
            albumList: { _, _ in
                .fixed(
                    albums,
                    answers: UnansweredCount(),
                    sections: [],
                    extra: .albumGrid(
                        canShuffle: true,
                        grouped: false,
                        everyCardShowsArtistLine: true
                    )
                )
            },
            albumPlaceReads: { _, _, _, _ in .fixed(nil) },
            composerList: { _ in
                switch read {
                case .listed:
                    .fixed(composers, answers: UnansweredCount())
                case .empty:
                    .fixed([], answers: UnansweredCount())
                case .unreadable:
                    .failing(
                        BridgeError.Diagnostic(
                            category: .databaseBusy,
                            detail: "The library file is busy."
                        ),
                        answers: UnansweredCount()
                    )
                }
            },
            artistList: { _ in
                .fixed(artists, answers: UnansweredCount())
            },
            playlistReads: PlaylistReads(
                playlists: LibraryView.noPlaylists,
                playlistAddTargets: LibraryView.noPlaylistAddTargets,
                canCreatePlaylist: LibraryView.canCreatePlaylist
            ),
            personReads: PersonReads(
                head: { .fixed(answers: UnansweredCount()) { _ in nil } },
                sections: { _, _ in
                    .fixed(BridgePersonSections(sections: []))
                },
                shownText: { _, _ in
                    .fixed(BridgePersonShownText(bio: nil, links: nil))
                }
            )
        )
    }

    /// The scroll view of the artists or composers list: the first scroll
    /// view that is not the album grid's.
    private func listScroll(in host: NSView) -> NSScrollView? {
        func find(_ view: NSView) -> NSScrollView? {
            if let found = view as? NSScrollView,
                !(found is AlbumGridNSScrollView)
            {
                return found
            }
            return view.subviews.lazy.compactMap(find).first
        }
        return find(host)
    }

    /// Waits for the list of the shown view to show its rows, and returns its
    /// scroll view.
    private func shownList(in host: NSView) async throws -> NSScrollView {
        var found: NSScrollView?
        try await Wait.untilLaidOut(host) {
            found = listScroll(in: host)
            return (found?.documentView?.frame.height ?? 0) > 1_500
        }
        return try #require(found)
    }

    /// Waits for the list to stand at `offset`, or for 5 seconds, and says
    /// where it stands: it moves the clip view's bounds, which no frame
    /// shows.
    private func expectOffset(
        _ offset: Double,
        of scroll: NSScrollView,
        _ step: String
    ) async throws {
        let deadline = ContinuousClock.now.advanced(by: .seconds(5))
        let standing = { scroll.contentView.bounds.origin.y }
        try await Wait.until(
            notices: [
                Wait.Notice(
                    NSView.boundsDidChangeNotification,
                    of: scroll.contentView
                ),
                Wait.Notice(deadline: deadline),
            ]
        ) {
            abs(standing() - offset) < 1 || ContinuousClock.now >= deadline
        }
        #expect(
            abs(standing() - offset) < 1,
            "\(step): the list stands at \(standing()), not at \(offset)"
        )
    }

    /// Hosts the Library over `library` as the main window hosts it, and
    /// runs `body` with its stores and its tree.
    private func open(
        _ library: Library,
        _ body: (UiStore, LibraryBrowseSession, NSView) async throws -> Void
    ) async throws {
        let uiStore = UiStore()
        let session = LibraryBrowseSession(library: library, uiStore: uiStore)
        session.start()
        let view = LibraryView()
            .hostedAsMainContent()
            .environment(library)
            .environment(uiStore)
            .environment(session)
            .environment(LibraryProjectionStore(library: library))
        try await AppHostedView.open(view, size: Self.size) { _, host in
            try await body(uiStore, session, host)
        }
    }

    /// Shows the artists list at its top and scrolls it down until the
    /// heading has collapsed; returns the list and where its clip view
    /// stands.
    private func scrollArtists(
        _ uiStore: UiStore,
        _ session: LibraryBrowseSession,
        in host: NSView
    ) async throws -> (list: NSScrollView, left: Double) {
        uiStore.setLibraryBrowserMode(.artists)
        let first = try await shownList(in: host)
        #expect(session.headerCollapse.progress == 0)
        first.contentView.scroll(to: NSPoint(x: 0, y: 500))
        first.reflectScrolledClipView(first.contentView)
        // SwiftUI reads the scroll geometry in the next layout and display
        // pass.
        host.layoutSubtreeIfNeeded()
        host.displayIfNeeded()
        try await Wait.until("the heading to collapse with the scroll") {
            session.headerCollapse.progress == 1
        }
        return (first, first.contentView.bounds.origin.y)
    }

    @Test(
        "The artists list returns at its offset and the composers list opens at its top"
    )
    func listsKeepTheirScroll() async throws {
        try await open(Self.library()) { uiStore, session, host in
            let (_, left) = try await scrollArtists(uiStore, session, in: host)
            // Where the clip view stands, which the list returns to; the
            // offset the session keeps adds the list's top inset.
            let kept = session.artistsScroll.offset
            #expect(left > 400, "the artists list stands at \(left)")
            #expect(kept >= left, "the artists list kept \(kept)")

            // Albums and back.
            uiStore.setLibraryBrowserMode(.albums)
            try await Wait.untilLaidOut(host) {
                host.firstDescendant(ofType: AlbumGridNSScrollView.self) != nil
            }
            uiStore.setLibraryBrowserMode(.artists)
            let again = try await shownList(in: host)
            try await expectOffset(left, of: again, "after Albums")
            #expect(session.headerCollapse.progress == 1)

            // Composers, opened for the first time: at their top, with the
            // heading expanded.
            uiStore.setLibraryBrowserMode(.composers)
            try await Wait.until("the heading to expand over the composers") {
                session.headerCollapse.progress == 0
            }
            let composers = try await shownList(in: host)
            #expect(composers.contentView.bounds.origin.y < 1)
            #expect(session.composersScroll.offset == 0)

            // Artists again: the heading collapses as the kept offset does.
            uiStore.setLibraryBrowserMode(.artists)
            try await Wait.until("the heading to collapse over the artists") {
                session.headerCollapse.progress == 1
            }
            let last = try await shownList(in: host)
            try await expectOffset(left, of: last, "after Composers")
        }
    }

    /// A view that shows its empty state or its error is at its top, so the
    /// heading over it is expanded, though the view before it was scrolled.
    @Test(
        "The heading is expanded over a composers view that is empty or unreadable",
        arguments: [ComposersRead.empty, .unreadable]
    )
    func headingExpandsOverAViewWithNoList(read: ComposersRead) async throws {
        try await open(Self.library(composers: read)) {
            uiStore,
            session,
            host in
            _ = try await scrollArtists(uiStore, session, in: host)
            uiStore.setLibraryBrowserMode(.composers)
            try await Wait.until("the heading to expand over the composers") {
                session.headerCollapse.progress == 0
            }
        }
    }
}
