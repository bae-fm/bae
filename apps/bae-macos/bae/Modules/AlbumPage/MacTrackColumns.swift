import AlbumGrid
import AlbumTracks
import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import OSLog
import SwiftUI

private let logger = Logger.bae("TrackColumns")

/// The track list under an album's detail card. Each side or disc lays out in
/// two column slots (core says where a side splits across both), so every row
/// gets one column's width and ends its duration at the same x.
struct MacTrackColumns: View {
    @CountsBody(MacTrackColumns.self)
    private var countsBody

    /// The shown release's tracks by side, in playing order.
    let groups: [TrackGroup]
    /// Where core places the track the page's request named, whose row its
    /// column builds whether or not the row is in view.
    let revealedPlace: BridgeRevealedTrackPlace?
    let isCompilation: Bool
    let onPlayFromTrack: (String) -> Void
    let onTogglePlayPause: () -> Void
    let onAddNext: (String) -> Void
    let onAddToQueue: (String) -> Void
    let onExportTrack: (String) -> Void
    /// Rate a track with these stars, or clear its rating with none; `nil` for
    /// a person who can't rate.
    let onRateTrack: (String, BridgeStars?) -> Void
    /// Turn the person's heart on a track on or off, returning once the write
    /// does.
    let onSetTrackHearted: (String, Bool) async -> Void
    var playlists = TrackPlaylistChoices.none
    var picking: TrackPicking?

    @Environment(UiStore.self)
    private var uiStore: UiStore?
    @Environment(BugReports.self)
    private var bugReports: BugReports?

    @ScaledMetric(relativeTo: .body)
    private var rowHeight: CGFloat = 40
    @ScaledMetric(relativeTo: .body)
    private var rowHeightCompilation: CGFloat = 52
    /// The widest of the release's position labels, so every row's number
    /// column is as wide.
    private var widestPosition: CGFloat {
        MacTrackLead.widestNumber(
            of: groups.flatMap(\.tracks).map(\.positionText)
        )
    }

    var body: some View {
        let positionWidth = widestPosition
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(groups.enumerated()), id: \.offset) {
                groupIndex,
                group in
                if let heading = group.heading {
                    MacEyebrow(verbatim: heading.text)
                        .padding(.top, groupIndex == 0 ? 0 : ThemeSpace.edge)
                        .padding(.bottom, ThemeSpace.compact)
                }
                TrackColumnSlots {
                    if let start = group.secondColumnStart {
                        trackColumn(
                            tracks: Array(group.tracks.prefix(start)),
                            revealedRow: revealedRow(
                                group: groupIndex,
                                column: 0
                            ),
                            positionWidth: positionWidth
                        )
                        trackColumn(
                            tracks: Array(group.tracks.dropFirst(start)),
                            revealedRow: revealedRow(
                                group: groupIndex,
                                column: 1
                            ),
                            positionWidth: positionWidth
                        )
                    }
                    else {
                        trackColumn(
                            tracks: group.tracks,
                            revealedRow: revealedRow(
                                group: groupIndex,
                                column: 0
                            ),
                            positionWidth: positionWidth
                        )
                    }
                }
                if let duration = group.totalDuration {
                    Text(duration.text)
                        .themeText(.fine)
                        .foregroundStyle(Theme.textTertiary)
                        .padding(.top, ThemeSpace.related)
                }
            }
        }
        .onChange(of: placeOfNoRow, initial: true) { _, place in
            if let place { report(placeOfNoRow: place) }
        }
        .countsLayout(countsBody)
    }

    /// The row of the column `column` of the group `group` that core places
    /// the request's track at, if it places it there.
    private func revealedRow(group: Int, column: Int) -> Int? {
        guard placeOfNoRow == nil, let place = revealedPlace,
            place.group == group, place.column == column
        else { return nil }
        return Int(place.row)
    }

    /// The place core gave for the request's track when no row of `groups` is
    /// there. Core answers the place with the tracks in one read, so such a
    /// place is a bug in core's answer, which the list reports and builds no
    /// row for.
    private var placeOfNoRow: BridgeRevealedTrackPlace? {
        guard let place = revealedPlace else { return nil }
        let number = Int(place.group)
        guard groups.indices.contains(number) else { return place }
        let group = groups[number]
        let tracks = group.tracks.count
        let columns =
            group.secondColumnStart.map { [$0, tracks - $0] } ?? [tracks]
        let column = Int(place.column)
        guard columns.indices.contains(column), place.row < columns[column]
        else { return place }
        return nil
    }

    private func report(placeOfNoRow place: BridgeRevealedTrackPlace) {
        let error = logger.reportBug(
            operation: "reveal a track",
            detail: AppBug(
                "core places the revealed track where the list has no row",
                localDetail: "group \(place.group), column \(place.column), "
                    + "row \(place.row)"
            ),
            to: bugReports
        )
        uiStore?.showError(error)
    }

    private func trackColumn(
        tracks: [Track],
        revealedRow: Int?,
        positionWidth: CGFloat
    ) -> some View {
        VisibleTrackColumn(
            tracks: tracks,
            rowHeight: isCompilation ? rowHeightCompilation : rowHeight,
            revealedRow: revealedRow
        ) { track in
            TrackRowView(
                track: track,
                // Core sets this only for a compilation.
                artist: track.displayArtist?.text,
                positionWidth: positionWidth,
                onPlay: { onPlayFromTrack(track.id) },
                onTogglePlayPause: onTogglePlayPause,
                onAddNext: onAddNext,
                onAddToQueue: onAddToQueue,
                onExportTrack: onExportTrack,
                onRate: { onRateTrack(track.id, $0) },
                onSetHearted: { await onSetTrackHearted(track.id, $0) },
                playlists: playlists,
                picking: picking
            )
        }
        // VoiceOver reads each column in track order before moving to the next.
        .accessibilityElement(children: .contain)
    }
}

/// Places each track column in one of two equal-width slots. A side that
/// fits in the first column leaves the second slot empty.
struct TrackColumnSlots: MeasuringLayout {
    private func columnWidth(in width: CGFloat) -> CGFloat {
        max(0, width - ThemeSpace.page) / 2
    }

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout MeasuredSizes
    ) -> CGSize {
        let width: CGFloat? = proposal.width.flatMap { $0.isFinite ? $0 : nil }
        let slotWidth = width.map { columnWidth(in: $0) }
        let sizes = subviews.enumerated()
            .map { index, column in
                cache.size(of: column, at: index, width: slotWidth)
            }
        guard var largest = sizes.first else {
            preconditionFailure("A track group needs a column.")
        }
        for size in sizes.dropFirst() {
            largest.width = max(largest.width, size.width)
            largest.height = max(largest.height, size.height)
        }
        return CGSize(
            width: width ?? largest.width * 2 + ThemeSpace.page,
            height: largest.height
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal _: ProposedViewSize,
        subviews: Subviews,
        cache: inout MeasuredSizes
    ) {
        let slotWidth = columnWidth(in: bounds.width)
        for (index, column) in subviews.enumerated() {
            let size = cache.size(of: column, at: index, width: slotWidth)
            column.place(
                at: CGPoint(
                    x: bounds.minX + CGFloat(index)
                        * (slotWidth + ThemeSpace.page),
                    y: bounds.minY
                ),
                anchor: .topLeading,
                proposal: ProposedViewSize(size)
            )
        }
    }
}

/// A column of track rows, as tall as all its rows, whose AppKit view builds
/// the rows that come into the visible part of its scroll or a margin around
/// it, and the row core places the request's track at. The scroll reaches only that
/// view's own layout, so no body runs while the person scrolls.
private struct VisibleTrackColumn<Row: View & Equatable>: View {
    @CountsBody(VisibleTrackColumn.self)
    private var countsBody

    let tracks: [Track]
    let rowHeight: CGFloat
    /// The row of the track the page's request named, which the column
    /// builds whether or not it is in view.
    let revealedRow: Int?
    let row: (Track) -> Row

    var body: some View {
        TrackColumnLayout(rowHeight: rowHeight, count: tracks.count) {
            // A row hosted apart from this tree reports nothing to the grid,
            // so a clear marker at the row's place reports it.
            if let revealedRow {
                Color.clear
                    .revealsAsTrackRow(tracks[revealedRow].id)
                    .accessibilityHidden(true)
                    .layoutValue(key: TrackColumnRow.self, value: revealedRow)
            }
        }
        .background(
            TrackRowsColumn(
                count: tracks.count,
                rowHeight: rowHeight,
                revealedRow: revealedRow,
                row: { row(tracks[$0]) }
            )
        )
        .countsLayout(countsBody)
    }
}

/// The AppKit view of a track column: as wide as it is offered and as tall as
/// all its rows, it hosts each row it builds in a hosting view of its own,
/// with the values the rows read from this view's environment.
private struct TrackRowsColumn<Row: View & Equatable>: NSViewRepresentable {
    let count: Int
    let rowHeight: CGFloat
    let revealedRow: Int?
    let row: @MainActor (Int) -> Row

    @Environment(UiStore.self)
    private var uiStore: UiStore?
    @Environment(AlbumDetailsReads.self)
    private var detailsReads: AlbumDetailsReads?
    @Environment(BugReports.self)
    private var bugReports: BugReports?
    @Environment(Library.self)
    private var library: Library?
    @Environment(ImageStore.self)
    private var imageStore: ImageStore?
    @Environment(Departure.self)
    private var departure: Departure?
    @Environment(\.trackSaves)
    private var trackSaves
    private var hostedWork = HostedWork()

    func makeNSView(context _: Context) -> TrackRowsView<Row> {
        TrackRowsView()
    }

    func updateNSView(_ view: TrackRowsView<Row>, context: Context) {
        let hosted = context.environment.hostedEnvironment
        let stores = RowStores(
            uiStore: uiStore,
            detailsReads: detailsReads,
            bugReports: bugReports,
            library: library,
            imageStore: imageStore,
            departure: departure,
            trackSaves: trackSaves
        )
        let work = hostedWork
        view.update(
            count: count,
            rowHeight: rowHeight,
            revealedRow: revealedRow,
            surroundings: Surroundings(hosted: hosted, stores: stores),
            rows: HostedRows(make: row) { row in
                work.install(
                    on: hosted.install(on: stores.install(on: AnyView(row)))
                )
            }
        )
    }
}

/// How a track column makes the row at an index, and draws a row in its
/// surroundings.
private struct HostedRows<Row: View & Equatable> {
    let make: @MainActor (Int) -> Row
    let install: @MainActor (Row) -> AnyView
}

/// What a track column's rows are drawn inside: the window host's values and
/// the ones the column sets on its rows. A row drawn inside other
/// surroundings is drawn again.
private struct Surroundings: Equatable {
    let hosted: HostedEnvironment
    let stores: RowStores

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.hosted == rhs.hosted && lhs.stores == rhs.stores
    }
}

/// The values a row reads that the track column's environment sets apart from
/// the window's host, each set on a row when the column has it. Two are
/// equal when they set the same objects.
private struct RowStores: Equatable {
    let uiStore: UiStore?
    let detailsReads: AlbumDetailsReads?
    let bugReports: BugReports?
    let library: Library?
    let imageStore: ImageStore?
    let departure: Departure?
    let trackSaves: LatestStream<Double>?

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.uiStore === rhs.uiStore && lhs.detailsReads === rhs.detailsReads
            && lhs.bugReports === rhs.bugReports
            && lhs.library === rhs.library
            && lhs.imageStore === rhs.imageStore
            && lhs.departure === rhs.departure
            && lhs.trackSaves === rhs.trackSaves
    }

    @MainActor
    func install(on content: AnyView) -> AnyView {
        var view = content
        if let uiStore { view = AnyView(view.environment(uiStore)) }
        if let detailsReads {
            view = AnyView(view.environment(detailsReads))
        }
        if let bugReports { view = AnyView(view.environment(bugReports)) }
        if let library { view = AnyView(view.environment(library)) }
        if let imageStore { view = AnyView(view.environment(imageStore)) }
        view = AnyView(view.environment(\.trackSaves, trackSaves))
        if let departure {
            view = AnyView(view.turnedOffWhileLeaving(departure))
        }
        return view
    }
}

/// Hosts the rows of a track column that its scroll shows, plus a margin, in
/// blocks, and the revealed row. It reads its clip view's visible rectangle
/// as the scroll or its place moves it, and builds the rows it lacks then,
/// and runs no body of the column's SwiftUI views to do it.
private final class TrackRowsView<Row: View & Equatable>: NSView {
    /// The rows in a block: the span's ends are multiples of it, and it
    /// reaches a block beyond each edge of the visible part.
    static var block: Int { 10 }

    private var count = 0
    private var rowHeight: CGFloat = 1
    private var revealedRow: Int?
    private var rows: HostedRows<Row>?
    private var surroundings: Surroundings?
    /// The rows in view, in blocks, as the scroll last showed them.
    private var span = 0..<0
    /// The hosted rows, by index, each with the row it draws.
    private var hosts: [Int: (view: NSHostingView<AnyView>, row: Row)] = [:]
    /// The views whose scroll or place moves this one in the window: the
    /// clip view and each view between this one and its scroll's document.
    private var observed: [NSView] = []

    override var isFlipped: Bool { true }

    /// Passes no invalidation on: the column gives this view its size, which
    /// no row changes. AppKit invalidates the size as SwiftUI puts the view
    /// into the window, inside the window's layout, and SwiftUI would take it
    /// as a new size and lay the window out again.
    override func invalidateIntrinsicContentSize() {}

    /// Takes the column's rows: each built row whose row or surroundings
    /// changed draws again, and the rows built change to the ones the scroll
    /// and the reveal call for.
    func update(
        count: Int,
        rowHeight: CGFloat,
        revealedRow: Int?,
        surroundings: Surroundings,
        rows: HostedRows<Row>
    ) {
        precondition(
            rowHeight > 0,
            "a track column's row height is not positive"
        )
        let moved = rowHeight != self.rowHeight
        self.count = count
        self.rowHeight = rowHeight
        self.revealedRow = revealedRow
        self.rows = rows
        let moves = surroundings != self.surroundings
        self.surroundings = surroundings
        for (index, host) in hosts where index < count {
            let row = rows.make(index)
            guard moves || row != host.row else { continue }
            host.view.rootView = rows.install(row)
            // In the window's turn, as a row of the window's own tree would.
            host.view.layoutSubtreeIfNeeded()
            hosts[index] = (host.view, row)
        }
        if moved { needsLayout = true }
        span = visibleSpan()
        buildRows()
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        let center = NotificationCenter.default
        for view in observed {
            center.removeObserver(self, name: nil, object: view)
        }
        observed = []
        if let clip = enclosingScrollView?.contentView {
            clip.postsBoundsChangedNotifications = true
            center.addObserver(
                self,
                selector: #selector(moved),
                name: NSView.boundsDidChangeNotification,
                object: clip
            )
            observed.append(clip)
            var view: NSView? = self
            while let current = view, current !== clip {
                current.postsFrameChangedNotifications = true
                center.addObserver(
                    self,
                    selector: #selector(moved),
                    name: NSView.frameDidChangeNotification,
                    object: current
                )
                observed.append(current)
                view = current.superview
            }
        }
        moved()
    }

    override func layout() {
        super.layout()
        for (index, host) in hosts {
            host.view.frame = frame(ofRow: index)
        }
        moved()
    }

    @objc
    private func moved() {
        let now = visibleSpan()
        guard now != span else { return }
        span = now
        buildRows()
    }

    /// The rows that `visibleRect` reaches, widened to whole blocks and a
    /// block beyond each edge; none while the view has no window.
    private func visibleSpan() -> Range<Int> {
        guard window != nil else { return 0..<0 }
        // The visible rectangle reaches past this view's own bounds.
        let rect = visibleRect.intersection(bounds)
        guard !rect.isNull, !rect.isEmpty else { return 0..<0 }
        let block = Self.block
        let first = Int((rect.minY / rowHeight).rounded(.down))
        let end = Int((rect.maxY / rowHeight).rounded(.up))
        return max(0, first / block * block - block)..<max(0, end / block + 2)
            * block
    }

    /// Hosts each row of the span and the revealed row that it has not
    /// built, and drops the rows past the column's end. A row it built stays
    /// while the column lives, so a span that passes as the column moves, or
    /// a scroll back, builds no row again.
    private func buildRows() {
        var wanted = Set((0..<count).clamped(to: span))
        if let revealedRow { wanted.insert(revealedRow) }
        for (index, host) in hosts where index >= count {
            host.view.removeFromSuperview()
            hosts[index] = nil
        }
        guard let rows else { return }
        for index in wanted.sorted() where hosts[index] == nil {
            let row = rows.make(index)
            let host = NSHostingView(rootView: rows.install(row))
            host.sizingOptions = []
            host.safeAreaRegions = []
            host.frame = frame(ofRow: index)
            // VoiceOver reads the subviews in order: each row goes before
            // the first built row after it.
            if let next = hosts.filter({ $0.key > index })
                .min(by: { $0.key < $1.key })
            {
                addSubview(
                    host,
                    positioned: .below,
                    relativeTo: next.value.view
                )
            }
            else {
                addSubview(host)
            }
            // In the turn that called for the row, as a row of the window's
            // own tree would.
            host.layoutSubtreeIfNeeded()
            hosts[index] = (host, row)
        }
    }

    private func frame(ofRow index: Int) -> NSRect {
        NSRect(
            x: 0,
            y: rowHeight * CGFloat(index),
            width: bounds.width,
            height: rowHeight
        )
    }
}

/// The row of the column that the subview of a `TrackColumnLayout` stands
/// at, one row tall.
private struct TrackColumnRow: LayoutValueKey {
    static let defaultValue = 0
}

/// A column of track rows, each `rowHeight` tall and as wide as the column,
/// one under another, that places each subview at its row. The column's
/// height follows from the number of rows, so the layout asks no subview its
/// size, and it gives no guide, so its parent asks no subview where its
/// guides are.
private struct TrackColumnLayout: GuidelessLayout {
    let rowHeight: CGFloat
    /// The rows of the whole column, built or not.
    let count: Int

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews _: Subviews,
        cache _: inout ()
    ) -> CGSize {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: rowHeight * CGFloat(count)
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal _: ProposedViewSize,
        subviews: Subviews,
        cache _: inout ()
    ) {
        let row = ProposedViewSize(width: bounds.width, height: rowHeight)
        for subview in subviews {
            subview.place(
                at: CGPoint(
                    x: bounds.minX,
                    y: bounds.minY + rowHeight
                        * CGFloat(subview[TrackColumnRow.self])
                ),
                proposal: row
            )
        }
    }
}
