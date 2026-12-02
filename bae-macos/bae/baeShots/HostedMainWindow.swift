import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The app's main window, title bar, side pane and now playing bar, over a
/// library of twenty albums by artists of one, two or three albums each, in
/// a window placed on the shot display.
@MainActor
struct HostedMainWindow {
    /// The app's main window as the person's Mac lays it out.
    nonisolated static let windowSize = CGSize(width: 1350, height: 882)
    nonisolated static let albumCount = 20

    /// Where the grid is scrolled before a toggle.
    enum Place: Sendable, CustomStringConvertible {
        case top
        /// This share of the way from the top to the end.
        case share(Double)
        /// This many points short of the end.
        case beforeEnd(CGFloat)
        case end
        /// This many points from the top, wherever that stands in a row.
        case offset(CGFloat)

        var description: String {
            switch self {
            case .top: "top"
            case .share(let share): "share\(Int(share * 100))"
            case .beforeEnd(let points): "end-\(Int(points))"
            case .end: "end"
            case .offset(let points): "offset\(Int(points))"
            }
        }
    }

    let window: NSWindow
    let uiStore: UiStore
    let session: LibraryBrowseSession

    /// Twenty albums named by position, with the boards' placeholder covers,
    /// and a detail for each: its album's title over a release of fifteen
    /// tracks.
    static func host(
        uiStore: UiStore,
        openPosition: Int?,
        on visible: CGRect,
        credits: Int = 0,
        readDelay: Duration? = nil
    ) async throws -> HostedMainWindow {
        let covers = ShotScene.boardAlbums().map(\.album.title)
        let albums = albums(covers: covers)
        let tracks = PreviewData.boardAlbumDetail(
            tracks: (1...15).map { ("Track \($0)", UInt64(180 + $0 * 7)) }
        )
        let details = albums.map { appearance in
            var detail = tracks
            detail.album.id = appearance.album.id
            detail.album.title = appearance.album.title
            Self.addCredits(credits, to: &detail)
            return detail
        }
        let open = openPosition ?? 0
        let backing = ShotScene.boardLibraryBacking(
            uiStore: uiStore,
            albums: albums,
            sections: artists(covers: covers),
            openAlbum: openPosition != nil,
            readDelay: readDelay,
            detail: details[open],
            otherDetails: details.enumerated().filter { $0.offset != open }
                .map(\.element)
        )
        let images = ShotScene.coverStore()
        let size = HostedMainWindow.windowSize
        let root = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: ShotScene.idlePlayback(),
            images: images,
            size: size
        )
        let hosting = NSHostingController(
            rootView: root.modalWindows(ModalWindows())
        )
        let window = NSWindow(contentViewController: hosting)
        window.showOnlyWindowButtons()
        hosting.safeAreaRegions.remove(.container)
        window.setContentSize(size)
        window.title = ""
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        window.setFrameTopLeftPoint(
            NSPoint(x: visible.minX, y: visible.maxY)
        )
        window.orderFrontRegardless()
        let hosted = HostedMainWindow(
            window: window,
            uiStore: uiStore,
            session: backing.session
        )
        try await Wait.until { backing.session.albums.list?.delivered != nil }
        try await hosted.settle()
        return hosted
    }

    /// `count` credit rows under the tracks, which make the detail taller
    /// than the grid's visible area when there are many.
    private static func addCredits(
        _ count: Int,
        to detail: inout BridgeAlbumDetail
    ) {
        guard count > 0 else { return }
        let rows = (1...count)
            .map {
                BridgeCreditRow(
                    role: .word("Role \($0)"),
                    artists: .named("Credited Name \($0)"),
                    tracks: []
                )
            }
        detail.releases[0].hasCredits = true
        detail.releases[0].credits = rows
        detail.shownRelease.hasCredits = true
        detail.shownRelease.credits = rows
    }

    /// Twenty albums named by position, with the boards' placeholder covers.
    private static func albums(covers: [String]) -> [BridgeAlbumAppearance] {
        (0..<albumCount)
            .map { index in
                BridgeAlbumAppearance(
                    album: BridgeAlbum(
                        id: "grid-\(index)",
                        title: "Album Title \(index)",
                        year: 1990,
                        isCompilation: false,
                        artistLine: .named("Artist Name"),
                        releaseIds: ["rel-grid-\(index)"],
                        primaryReleaseId: "rel-grid-\(index)",
                        cover: ShotScene.cover(covers[index % covers.count])
                    ),
                    primaryReleaseUnplayable: false,
                    displayArtistLine: .named("Artist Name")
                )
            }
    }

    /// The artists of the twenty albums, in turn of one, three and two
    /// albums each.
    private static func artists(covers: [String])
        -> [BridgeLibraryBrowseSection]
    {
        var sections: [BridgeLibraryBrowseSection] = []
        var first = 0
        while first < albumCount {
            let count = min([1, 3, 2][sections.count % 3], albumCount - first)
            sections.append(
                BridgeLibraryBrowseSection(
                    id: "artist-\(sections.count)",
                    title: "Artist \(sections.count)",
                    image: ShotScene.cover(covers[first % covers.count]),
                    firstPosition: UInt64(first),
                    albumCount: UInt64(count),
                    artistLines: Array(repeating: false, count: count),
                    countLine: BridgeCountLabel(
                        key: "core.library.album_count",
                        count: UInt64(count)
                    )
                )
            )
            first += count
        }
        return sections
    }

    /// Groups the grid by artist, as the person's Group by artist does, and
    /// waits until the grid stands on the grouped rows.
    func groupByArtist() async throws {
        try await resizing {
            session.setGroupAlbumsByArtist(true)
            try await Wait.until { regrouped(true) }
        }
        // The grid keeps drawing the flat list until it can draw the
        // grouped one, whose headings make its content taller.
        try await settle()
    }

    /// Runs `change`, and returns once the grid's content has taken another
    /// height.
    func resizing(_ change: () async throws -> Void) async throws {
        let document = try #require(scrollView?.documentView)
        let height = document.frame.height
        try await change()
        document.postsFrameChangedNotifications = true
        try await Wait.until(
            notices: [.init(NSView.frameDidChangeNotification, of: document)]
        ) {
            document.frame.height != height
        }
    }

    /// Whether the library's list has its first rows, grouped by artist
    /// with its headings when `grouped`.
    func regrouped(_ grouped: Bool) -> Bool {
        guard let list = session.albums.list, list.delivered != nil else {
            return false
        }
        return list.readsHeadings == grouped
            && (!grouped || !list.sections.isEmpty)
    }

    /// Whether the library's list has its first rows in the order of an
    /// ascending sort when `ascending`: the last album first.
    func sorted(ascending: Bool) -> Bool {
        let first = session.albums.list?.delivered?.row(at: 0)?.id
        return first == "grid-\(ascending ? Self.albumCount - 1 : 0)"
    }

    /// The grid's scroll view: the widest one, with the tallest content.
    var scrollView: NSScrollView? {
        var found: [NSScrollView] = []
        func collect(_ view: NSView) {
            if let scrollView = view as? NSScrollView {
                found.append(scrollView)
            }
            view.subviews.forEach(collect)
        }
        if let content = window.contentView { collect(content) }
        return found.filter { $0.frame.width > 600 }
            .max {
                ($0.documentView?.frame.height ?? 0)
                    < ($1.documentView?.frame.height ?? 0)
            }
    }

    struct ScrollState: Equatable {
        let offset: CGFloat
        let max: CGFloat
    }

    func scrollState() -> ScrollState {
        guard let scrollView else { return ScrollState(offset: 0, max: 0) }
        let clip = scrollView.contentView
        let height = scrollView.documentView?.frame.height ?? 0
        return ScrollState(
            offset: clip.bounds.origin.y,
            max: Swift.max(0, height - clip.bounds.height)
        )
    }

    private struct Standing: Equatable {
        let frames: [CGRect]
        let scroll: ScrollState
    }

    func settle() async throws {
        guard let content = window.contentView else { return }
        try await Wait.untilSteady {
            content.layoutSubtreeIfNeeded()
            var frames: [CGRect] = []
            func collect(_ view: NSView) {
                frames.append(view.frame)
                view.subviews.forEach(collect)
            }
            collect(content)
            return Standing(frames: frames, scroll: scrollState())
        }
    }

    /// Scroll to `place`, and again as the lazy grid lays out the rows
    /// there and the content's height changes, until the scroll stands
    /// there.
    func place(_ place: Place) async throws {
        for _ in 0..<20 {
            let state = scrollState()
            let target: CGFloat =
                switch place {
                case .top: 0
                case .share(let share): (state.max * share).rounded()
                case .beforeEnd(let points): Swift.max(0, state.max - points)
                case .end: state.max
                case .offset(let points): Swift.min(points, state.max)
                }
            if abs(state.offset - target) < 0.5 { return }
            try await scroll(to: target)
        }
    }

    private func scroll(to offset: CGFloat) async throws {
        let scrollView = try #require(scrollView)
        let clip = scrollView.contentView
        clip.scroll(to: NSPoint(x: 0, y: offset))
        scrollView.reflectScrolledClipView(clip)
        try await settle()
    }
}
