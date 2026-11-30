import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// An album grid over `albums`, hosted in a 1180 by 720 window with the stores
/// it reads, where core places an album's card answered from the albums'
/// order and the sections.
@MainActor
struct HostedAlbumGrid {
    let window: NSWindow
    let host: NSView
    let uiStore: UiStore
    /// The grid's page reads not yet answered.
    let answers: UnansweredCount

    /// Six hundred albums, `grid-0` to `grid-599`.
    static let albums: [BridgeAlbum] = (0..<600)
        .map { index in
            makeBridgeAlbum(
                id: "grid-\(index)",
                title: "Album Title \(index)",
                artistNames: "Artist Name",
                primaryReleaseId: "rel-\(index)"
            )
        }

    /// What the grid's count carries: the flat grid's every card shows an
    /// artist line, and a grouped grid's cards show the lines its sections
    /// name.
    private static func count(grouped: Bool) -> BridgeListCountExtra {
        .albumGrid(
            canShuffle: true,
            grouped: grouped,
            everyCardShowsArtistLine: !grouped
        )
    }

    /// The list's reads over `rows`, grouped when there are `sections`.
    private static func queries(
        _ rows: [BridgeAlbumAppearance],
        answers: UnansweredCount,
        sections: [BridgeLibraryBrowseSection]
    ) -> BridgeListQueries<BridgeAlbumAppearance> {
        .fixed(
            rows,
            answers: answers,
            sections: sections,
            extra: count(grouped: !sections.isEmpty)
        )
    }

    /// `grid` builds the view holding the grid over the list it is given.
    /// `preloaded` loads every page up front instead of each as its rows show.
    static func host(
        preloaded: Bool,
        openAlbumId: String? = nil,
        sections: [BridgeLibraryBrowseSection] = [],
        rows fixtureRows: [BridgeAlbumAppearance]? = nil,
        onPlaceRead: @escaping @Sendable (String?) -> Void = { _ in },
        grid: (AlbumList) -> some View
    ) async throws -> HostedAlbumGrid {
        let uiStore = UiStore()
        let rows =
            fixtureRows
            ?? Self.albums.map {
                BridgeAlbumAppearance(
                    album: $0,
                    primaryReleaseUnplayable: false,
                    displayArtistLine: sections.isEmpty ? $0.artistLine : nil
                )
            }
        let answers = UnansweredCount()
        let list = AlbumList(
            queries: Self.queries(rows, answers: answers, sections: sections),
            onError: { error in
                preconditionFailure("Hosted grid failed: \(error)")
            }
        )
        await list.loadInitial()
        if preloaded {
            list.preloadRows(
                rows: rows,
                extra: Self.count(grouped: !sections.isEmpty)
            )
        }
        uiStore.selectAlbum(openAlbumId)
        let place = Self.place(in: rows.map(\.album), sections: sections)
        let library = Library(
            albumPlaceReads: { _, albumId, groupByArtist, sectionId in
                onPlaceRead(sectionId)
                return .fixed(place(albumId, groupByArtist))
            }
        )
        let view = AnyView(
            grid(list)
                .environment(uiStore)
                .environment(library)
                .environment(ImageStore.stub())
        )
        let frame = NSRect(x: 0, y: 0, width: 1180, height: 720)
        let host = NSHostingView(rootView: view)
        host.frame = frame
        let window = NSWindow(
            contentRect: frame,
            styleMask: [.titled],
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        window.contentView = host
        window.orderFront(nil)
        let hosted = HostedAlbumGrid(
            window: window,
            host: host,
            uiStore: uiStore,
            answers: answers
        )
        try await hosted.settle()
        return hosted
    }

    /// Where the grid's views are and where it is scrolled to.
    private struct Geometry: Equatable {
        let frames: [CGRect]
        let offset: CGPoint
    }

    /// The grid's geometry together with a value the test reads beside it.
    private struct Standing<Reading: Equatable>: Equatable {
        let geometry: Geometry
        let reading: Reading
    }

    private func geometry() -> Geometry {
        host.layoutSubtreeIfNeeded()
        return Geometry(
            frames: SnapshotTestSupport.descendants(of: host).map(\.frame),
            offset: scrollView?.contentView.bounds.origin ?? .zero
        )
    }

    /// Return once every page the grid asked for has come back and its views
    /// and scroll position have stopped moving, asking again if coming to
    /// rest asked for more pages. An animation still running is not waited
    /// for: its caller waits for its end first.
    ///
    /// `reading` is a value the test takes from the grid that the frames do
    /// not show, such as where a view reports itself to be: it must stand
    /// still across the idle too.
    func settle<Reading: Equatable>(
        reading: @MainActor () -> Reading
    ) async throws {
        while true {
            try await Wait.until { answers.value == 0 }
            try await Wait.untilSteady {
                Standing(geometry: geometry(), reading: reading())
            }
            if answers.value == 0 { return }
        }
    }

    func settle() async throws {
        try await settle { 0 }
    }

    /// Return once the grid is scrolled away from its top.
    func untilScrolled() async throws {
        let clip = try #require(scrollView).contentView
        let moves = Wait.Notice(NSView.boundsDidChangeNotification, of: clip)
        try await Wait.until(notices: [moves]) { clip.bounds.origin.y > 0 }
    }

    var scrollView: NSScrollView? {
        Self.findScrollView(in: host)
    }

    private static func findScrollView(in view: NSView) -> NSScrollView? {
        if let scrollView = view as? NSScrollView {
            return scrollView
        }
        for subview in view.subviews {
            if let found = findScrollView(in: subview) {
                return found
            }
        }
        return nil
    }
}

extension HostedAlbumGrid {
    /// Where core places an album's card among `albums`: each album has one
    /// card, in the section whose albums include its position when the grid
    /// groups by artist.
    fileprivate static func place(
        in albums: [BridgeAlbum],
        sections: [BridgeLibraryBrowseSection]
    ) -> @Sendable (String, Bool) -> BridgeAlbumPlace? {
        { albumId, groupByArtist in
            guard let position = albums.firstIndex(where: { $0.id == albumId })
            else { return nil }
            let section = sections.first {
                position >= Int($0.firstPosition)
                    && position < Int($0.firstPosition + $0.albumCount)
            }
            return BridgeAlbumPlace(
                position: UInt64(position),
                sectionId: groupByArtist ? section?.id : nil
            )
        }
    }
}
