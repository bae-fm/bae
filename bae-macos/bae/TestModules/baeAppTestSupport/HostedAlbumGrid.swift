import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

/// An album grid over `albums`, hosted in a 1180 by 720 window with the stores
/// it reads, where core places an album's card answered from the albums'
/// order and the sections.
@MainActor
struct HostedAlbumGrid {
    let window: NSWindow
    let host: NSView
    let uiStore: UiStore
    /// The open library's service when the grid reads the app's list, nil
    /// when it reads fixtures.
    var core: BaeKitServices.AppService?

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

    /// `grid` with the stores it draws with. The grid's slots are hosted
    /// apart from its tree, and take what the host installs for layers.
    private static func installed(
        _ grid: some View,
        uiStore: UiStore,
        library: Library
    ) -> AnyView {
        let images = ImageStore.stub()
        return AnyView(
            grid.layerEnvironment { content in
                content
                    .environment(uiStore)
                    .environment(library)
                    .environment(images)
            }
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
            },
            albumPageReads: Self.albumPages(for: rows.map(\.album))
        )
        let view = Self.installed(
            grid(list),
            uiStore: uiStore,
            library: library
        )
        let hosted = Self.show(view, uiStore: uiStore)
        try await hosted.settle()
        return hosted
    }

    /// `view` in a 1180 by 720 window, on screen.
    static func show(
        _ view: AnyView,
        uiStore: UiStore
    ) -> HostedAlbumGrid {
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
        return HostedAlbumGrid(
            window: window,
            host: host,
            uiStore: uiStore
        )
    }

    /// Return once the app has settled after the test's last change
    /// (`Wait.untilSettled`): every page the grid asked for has come back,
    /// and its views, its scroll position and its motions stand still.
    func settle() async throws {
        try await Wait.untilSettled(window: window, core: core)
    }

    /// Return once the grid is scrolled away from its top.
    func untilScrolled() async throws {
        let clip = try #require(scrollView).contentView
        let moves = Wait.Notice(NSView.boundsDidChangeNotification, of: clip)
        try await Wait.until(notices: [moves]) { clip.bounds.origin.y > 0 }
    }

    /// The slot of the open album's detail: the tallest slot that spans the
    /// grid's width.
    private var detailSlot: NSView? {
        guard let scrollView, let document = scrollView.documentView else {
            return nil
        }
        let width = scrollView.contentView.bounds.width
        return document.subviews
            .filter { $0.frame.width > width * 0.9 }
            .max { $0.frame.height < $1.frame.height }
    }

    /// Where the open detail starts below the top of the visible area.
    var detailTop: CGFloat? {
        guard let scrollView, let slot = detailSlot else { return nil }
        return slot.frame.minY - scrollView.contentView.bounds.origin.y
    }

    /// Whether `frame`, measured from the top of the open detail, is wholly
    /// inside the visible area.
    func detailFrameInView(_ frame: CGRect) -> Bool {
        guard let top = detailTop, let clip = scrollView?.contentView else {
            return false
        }
        return top + frame.minY > -0.5
            && top + frame.maxY < clip.bounds.height + 0.5
    }

    var scrollView: NSScrollView? {
        host.firstDescendant(ofType: NSScrollView.self)
    }
}

extension HostedAlbumGrid {
    /// The page of each fixture album, with one release and no tracks.
    private static func albumPages(for albums: [BridgeAlbum]) -> AlbumPageReads
    {
        let pages = Dictionary(
            albums.map { album in
                let release = makeBridgeRelease(
                    id: album.primaryReleaseId,
                    albumId: album.id
                )
                return (
                    album.id,
                    AlbumPageValue(
                        head: BridgeAlbumHead(
                            album: album,
                            rating: .stars(mine: nil, raters: nil)
                        ),
                        choices: BridgeAlbumReleaseChoices(
                            releases: [
                                BridgeReleaseChoice(
                                    id: release.id,
                                    name: release.name
                                )
                            ],
                            shownReleaseIndex: 0,
                            shownReleaseCanBecomePrimary: false,
                            showsReleaseChoices: false
                        ),
                        release: release,
                        trackList: BridgeAlbumTrackList(
                            trackGroups: [],
                            revealedItemIndex: nil
                        )
                    )
                )
            },
            uniquingKeysWith: { first, _ in first }
        )
        return AlbumPageReads(
            albumHead: {
                .fixed(answers: UnansweredCount()) { pages[$0]?.head }
            },
            albumReleaseChoices: {
                .fixed(answers: UnansweredCount()) {
                    pages[$0.albumId]?.choices
                }
            },
            albumRelease: {
                .fixed(answers: UnansweredCount()) {
                    pages[$0.albumId]?.release
                }
            },
            albumTrackList: {
                .fixed(answers: UnansweredCount()) {
                    pages[$0.albumId]?.trackList
                }
            }
        )
    }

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
