import AlbumGrid
import AlbumTracks
import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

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
                HStack(alignment: .top, spacing: ThemeSpace.page) {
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
                        // Not a `Spacer`: its default minimum length would
                        // claim its own width rather than take the share a
                        // sibling column takes. No height of its own, so it
                        // never stretches the list when it is given more
                        // height than the rows need.
                        Color.clear.frame(maxWidth: .infinity, maxHeight: 0)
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
        .countsLayout(countsBody)
    }

    /// The row of the column `column` of the group `group` that core places
    /// the request's track at, if it places it there.
    private func revealedRow(group: Int, column: Int) -> Int? {
        guard let place = revealedPlace, place.group == group,
            place.column == column
        else { return nil }
        return Int(place.row)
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
            .equatable()
        }
        // VoiceOver reads each column in track order before moving to the next.
        .accessibilityElement(children: .contain)
    }
}

/// A column of track rows that builds the rows in the visible part of its
/// scroll and a margin around it, and the row core places the request's
/// track at.
/// The column is as tall as all its rows, so its scroll and the rows' places
/// do not change as rows are built.
private struct VisibleTrackColumn<Row: View>: View {
    @CountsBody(VisibleTrackColumn.self)
    private var countsBody

    let tracks: [Track]
    let rowHeight: CGFloat
    /// The row of the track the page's request named, which the column
    /// builds whether or not it is in view.
    let revealedRow: Int?
    @ViewBuilder
    let row: (Track) -> Row
    /// The rows in view, in blocks of `VisibleSpanReader.block`, as the scroll last reported;
    /// none until the reader reports rows in view.
    @State
    private var visible: Range<Int> = 0..<0

    var body: some View {
        let built = builtRows
        TrackColumnLayout(rowHeight: rowHeight, count: tracks.count) {
            ForEach(built, id: \.self) { index in
                row(tracks[index])
                    .layoutValue(key: TrackRowIndex.self, value: index)
            }
        }
        .background(
            VisibleSpanReader(rowHeight: rowHeight) { span in
                visible = span
            }
        )
        .countsLayout(countsBody)
    }

    /// The indexes of the rows to build, in order.
    private var builtRows: [Int] {
        (0..<tracks.count)
            .filter {
                visible.contains($0) || $0 == revealedRow
            }
    }
}

/// The index of a track row in its column.
private struct TrackRowIndex: LayoutValueKey {
    static let defaultValue = 0
}

/// Reports the rows of a column that its scroll shows, plus a margin, in
/// blocks, when its scroll or its place moves them.
private struct VisibleSpanReader: NSViewRepresentable {
    /// The rows in a block: the span's ends are multiples of it, and it
    /// reaches a block beyond each edge of the visible part.
    static let block = 10

    let rowHeight: CGFloat
    let report: (Range<Int>) -> Void

    func makeNSView(context: Context) -> SpanView {
        SpanView()
    }

    func updateNSView(_ view: SpanView, context: Context) {
        // The report writes state, which a view update must not do: the
        // view measures when AppKit lays it out next.
        if view.rowHeight != rowHeight {
            view.rowHeight = rowHeight
            view.needsLayout = true
        }
        view.report = report
    }

    final class SpanView: NSView {
        var rowHeight: CGFloat = 1
        var report: ((Range<Int>) -> Void)?
        /// The span last reported: at first none, the span the column builds
        /// before any report, so a reader with no rows in view reports
        /// nothing.
        private var last: Range<Int> = 0..<0
        /// The views whose scroll or place moves this one in the window: the
        /// clip view and each view between this one and its scroll's
        /// document.
        private var observed: [NSView] = []

        override var isFlipped: Bool { true }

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
            measure()
        }

        override func layout() {
            super.layout()
            measure()
        }

        @objc
        private func moved() {
            measure()
        }

        /// Reports the rows that `visibleRect` reaches, once it differs from
        /// the last report.
        func measure() {
            guard window != nil else { return }
            precondition(
                rowHeight > 0,
                "a track column's row height is not positive"
            )
            // The visible rectangle reaches past this view's own bounds.
            let rect = visibleRect.intersection(bounds)
            let block = VisibleSpanReader.block
            var span = 0..<0
            if !rect.isNull, !rect.isEmpty {
                let first = Int((rect.minY / rowHeight).rounded(.down))
                let end = Int((rect.maxY / rowHeight).rounded(.up))
                span =
                    max(0, first / block * block - block)..<max(
                        0,
                        end / block + 2
                    ) * block
            }
            guard span != last else { return }
            last = span
            report?(span)
        }
    }
}

/// A column of track rows, each `rowHeight` tall and as wide as the column,
/// one under another. The column's height and each row's place follow from
/// the number of rows and each row's index, so the layout asks no row its size, and it gives no
/// guide, so its parent asks no row where its guides are.
private struct TrackColumnLayout: GuidelessLayout {
    let rowHeight: CGFloat
    /// The rows of the whole column, built or not.
    let count: Int

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: rowHeight * CGFloat(count)
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        let row = ProposedViewSize(width: bounds.width, height: rowHeight)
        for subview in subviews {
            let index = subview[TrackRowIndex.self]
            subview.place(
                at: CGPoint(
                    x: bounds.minX,
                    y: bounds.minY + rowHeight * CGFloat(index)
                ),
                proposal: row
            )
        }
    }
}
