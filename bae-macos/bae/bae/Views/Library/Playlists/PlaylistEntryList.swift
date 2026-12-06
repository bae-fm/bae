import BaeKit
import SwiftUI
import UniformTypeIdentifiers

/// A playlist's entries in order, each with the track menu. The playlist's owner moves an entry by dragging its row: the row
/// stays in place and dims, a copy follows the pointer, and a line marks the
/// edge of the row the entry would go beside; letting go writes the move.
/// Tracks or albums dragged from the window over the owner's rows draw the
/// same line, and letting go of them writes them in at that place; with no
/// entries, the list takes them at its top.
struct PlaylistEntryList: View {
    let head: BridgePlaylistHead
    let entries: [BridgePlaylistEntryRow]
    let play: (BridgePlaylistEntryRow) -> Void
    let remove: (BridgePlaylistEntryRow) -> Void
    /// Move the entry `positionId` to `place`, where core finds the entry's
    /// new place in the playlist, returning when the write returns.
    let move: (_ positionId: String, _ place: BridgeEntryPlace) async -> Void
    /// Put what `dropped` names at `place`, each string an album drag's
    /// payload or a track's id, returning when the write returns.
    let insert: (_ dropped: [String], _ place: BridgeInsertPlace) async -> Void

    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(\.listedTrackActions)
    private var listedTrackActions

    /// The entry the person is dragging; it holds nothing of the pointer, so
    /// a step of the drag changes it only when the drag begins or ends.
    @State
    private var drag: PlaylistEntryDrag?
    /// Where the pointer is, and what places the floating copy from it. No
    /// body reads it.
    @State
    private var pointer = PlaylistDragPointer()
    /// The order the list wrote, which it draws until the write returns. Then
    /// the list draws the playlist's rows, in the order the library stores.
    @State
    private var held: [String]?
    /// Where the list draws each row it has on screen, from top to bottom,
    /// by position id. A row's width is no part of it, so a resize of the
    /// window leaves it as it is and reruns no body.
    @State
    private var rowSpans: [String: PlaylistRowSpan] = [:]
    /// Where the tracks dragged in from the window would go, while the
    /// pointer holds them over a row.
    @State
    private var dropping: PlaylistDropTarget?
    /// Where the list wrote dropped tracks, which it marks until the write
    /// returns and the playlist's rows hold them.
    @State
    private var inserting: PlaylistDropTarget?

    private static let space = "playlistEntries"
    /// The height of the place a list with no entries takes dropped tracks.
    private static let emptyDropHeight = ThemeSpace.page

    @Environment(\.motionRecorder)
    private var motionRecorder

    private var canChange: Bool { head.summary.yours }

    var body: some View {
        #if DEBUG
            motionRecorder?.did(.playlistListBody)
        #endif
        return LazyVStack(spacing: 0) {
            ForEach(shown, id: \.positionId) { entry in
                // While a move's write runs, the numbers core gave the rows
                // no longer match the order drawn, so the rows draw none.
                PlaylistEntryRow(
                    entry: entry,
                    number: held == nil ? entry.number : nil,
                    lift: drag?.entry.positionId == entry.positionId
                        ? .lifted : .resting,
                    list: .playlist(playlistId: head.summary.id),
                    drags: !canChange,
                    play: { play(entry) },
                    remove: canChange ? { remove(entry) } : nil
                )
                .background(
                    GeometryReader { proxy in
                        Color.clear.preference(
                            key: PlaylistEntrySpansKey.self,
                            value: [
                                entry.positionId: PlaylistRowSpan(
                                    proxy.frame(in: .named(Self.space))
                                )
                            ]
                        )
                    }
                )
                .gesture(
                    dragGesture(entry),
                    including: canChange ? .all : .subviews
                )
            }
        }
        .coordinateSpace(name: Self.space)
        // A list with no entries keeps the page's width and a row's place,
        // where it takes dropped tracks.
        .frame(
            maxWidth: .infinity,
            minHeight: head.empty ? Self.emptyDropHeight : nil,
            alignment: .top
        )
        .onPreferenceChange(PlaylistEntrySpansKey.self) {
            rowSpans = $0
            if drag != nil { refreshTarget() }
        }
        .onDrop(
            of: [UTType.plainText],
            delegate: PlaylistDropDelegate(
                accepts: canChange,
                empty: head.empty,
                spans: rowSpans,
                dropping: $dropping,
                drop: drop,
                failed: { uiStore.showError($0) },
                bugReporter: bugReports
            )
        )
        .overlay(alignment: .topLeading) {
            insertLine(drag?.target?.edge ?? inserting?.edge ?? dropping?.edge)
            floatingLayer
        }
    }

    /// Write what `dropped` names in at `target`, marking the place until the
    /// write returns.
    private func drop(_ dropped: [String], at target: PlaylistDropTarget) {
        inserting = target
        Task {
            await insert(dropped, target.place)
            inserting = nil
        }
    }

    /// The entries as drawn: the order the list wrote until its write
    /// returns, else the playlist's rows.
    private var shown: [BridgePlaylistEntryRow] {
        guard let held else {
            return entries
        }
        let byId = Dictionary(
            uniqueKeysWithValues: entries.map { ($0.positionId, $0) }
        )
        return held.compactMap { byId[$0] }
    }

    /// The person's drag of `entry`.
    private func dragGesture(_ entry: BridgePlaylistEntryRow) -> some Gesture {
        DragGesture(
            minimumDistance: ThemeSpace.inline,
            coordinateSpace: .named(Self.space)
        )
        .onChanged { value in
            pointer.y = value.location.y
            if drag == nil {
                guard let span = rowSpans[entry.positionId] else { return }
                drag = PlaylistEntryDrag(
                    entry: entry,
                    grab: value.startLocation.y - span.minY,
                    height: span.height
                )
            }
            guard let drag else { return }
            pointer.floating.follow(top: pointer.y - drag.grab)
            refreshTarget()
        }
        .onEnded { _ in
            guard let finished = drag else { return }
            let target = finished.landing(over: rowSpans, pointerY: pointer.y)
            drag = nil
            guard let target else { return }
            held = target.order(moving: finished.entry, in: shown)
            Task {
                await move(
                    finished.entry.positionId,
                    .beside(place: target.place)
                )
                held = nil
            }
        }
    }

    /// Works out where the dragged entry would go from the pointer, and
    /// gives it to the observed target when it changed.
    private func refreshTarget() {
        guard let current = drag else { return }
        let target = current.landing(over: rowSpans, pointerY: pointer.y)
        if target != current.target { drag?.target = target }
    }

    /// The line at `edge`, where the dragged entry or tracks would go;
    /// nothing while they are over no place they can go.
    @ViewBuilder
    private func insertLine(_ edge: CGFloat?) -> some View {
        if let edge {
            MacQueueInsertLine()
                .offset(y: edge - 1)
        }
    }

    /// The dragged entry's row drawn at the pointer, in an AppKit layer that
    /// the pointer moves without SwiftUI.
    private var floatingLayer: some View {
        FloatingRowLayer(
            row: drag.map { drag in
                FloatingRowLayer.Row(
                    id: drag.entry.positionId,
                    content: AnyView(
                        PlaylistEntryCopy(entry: drag.entry)
                            .environment(playbackStore)
                            .environment(
                                \.listedTrackActions,
                                listedTrackActions
                            )
                    ),
                    height: drag.height,
                    top: pointer.y - drag.grab,
                    settlingTop: nil
                )
            },
            pointer: pointer.floating,
            onSettled: {}
        )
        .allowsHitTesting(false)
    }
}

/// Where the pointer is during an owner's drag of an entry, in the list's
/// space, and what places the floating copy from it. The list's views read
/// neither, so a move of the pointer reruns no body.
@MainActor
private final class PlaylistDragPointer {
    var y: CGFloat = 0
    let floating = FloatingRowPointer()
}

/// The entry the person is dragging, where in its row the pointer took hold,
/// and the row's height, in the list's own space.
private struct PlaylistEntryDrag {
    let entry: BridgePlaylistEntryRow
    let grab: CGFloat
    let height: CGFloat
    /// Where the entry would go: it changes only when the pointer moves the
    /// copy over another row's half.
    var target: PlaylistEntryTarget?

    /// The row the dragged copy's middle is over, from the rows' `spans`,
    /// and whether the entry goes before or after it; nil while the middle
    /// is over the dragged entry's own row or over no row.
    func landing(
        over spans: [String: PlaylistRowSpan],
        pointerY: CGFloat
    ) -> PlaylistEntryTarget? {
        let middle = pointerY - grab + height / 2
        guard let target = PlaylistEntryTarget(at: middle, over: spans),
            target.beside != entry.positionId
        else {
            return nil
        }
        return target
    }
}

/// Where a dropped entry or track goes: just before or just after the entry
/// `beside`, and the y of the row edge the line marks.
private struct PlaylistEntryTarget: Equatable {
    let beside: String
    let after: Bool
    let edge: CGFloat

    /// The place by the row at `y` among the rows' `spans`: after the row
    /// when `y` is in its lower half, else before it; nil over no row.
    init?(at y: CGFloat, over spans: [String: PlaylistRowSpan]) {
        guard
            let (positionId, span) = spans.first(where: {
                $0.value.minY <= y && y < $0.value.maxY
            })
        else {
            return nil
        }
        beside = positionId
        after = y >= span.midY
        edge = after ? span.maxY : span.minY
    }

    /// The place core is sent.
    var place: BridgeBesideEntry {
        after ? .after(positionId: beside) : .before(positionId: beside)
    }

    /// The order of `rows`' ids with `moved` at this place, which the list
    /// draws until the move's write returns.
    func order(
        moving moved: BridgePlaylistEntryRow,
        in rows: [BridgePlaylistEntryRow]
    ) -> [String] {
        var order = rows.map(\.positionId).filter { $0 != moved.positionId }
        let at = order.firstIndex(of: beside).map { after ? $0 + 1 : $0 }
        order.insert(moved.positionId, at: at ?? order.count)
        return order
    }
}

/// Where tracks dragged in from the window go: the top of a list with no
/// entries, which is the playlist's start, or beside a row.
private enum PlaylistDropTarget {
    case start
    case beside(PlaylistEntryTarget)

    /// The y the line marks.
    var edge: CGFloat {
        switch self {
        case .start: 0
        case .beside(let target): target.edge
        }
    }

    /// The place core is sent.
    var place: BridgeInsertPlace {
        switch self {
        case .start: .start
        case .beside(let target): .beside(place: target.place)
        }
    }
}

/// Tracks and albums dragged in from the window over the playlist's rows:
/// while they are held over a row, or over a list with no entries,
/// `dropping` is where they would go, and letting go hands their strings and
/// that place to `drop`. Only an owner's list `accepts` them.
private struct PlaylistDropDelegate: DropDelegate {
    let accepts: Bool
    /// Whether the playlist has no entries, so its start is the one place.
    let empty: Bool
    /// Each drawn row's span, in the list's space, where the drop's
    /// location is too.
    let spans: [String: PlaylistRowSpan]
    @Binding
    var dropping: PlaylistDropTarget?
    let drop: (_ dropped: [String], _ target: PlaylistDropTarget) -> Void
    /// Shows that a drop's items failed to load.
    let failed: @MainActor (DisplayError) -> Void
    /// Where a drop's items that fail to load are reported as a bug.
    let bugReporter: any BridgeBugReporter

    /// Where tracks at `y` would go.
    private func target(at y: CGFloat) -> PlaylistDropTarget? {
        if empty {
            return .start
        }
        return PlaylistEntryTarget(at: y, over: spans).map { .beside($0) }
    }

    func validateDrop(info: DropInfo) -> Bool {
        accepts && info.hasItemsConforming(to: [UTType.plainText])
    }

    func dropUpdated(info: DropInfo) -> DropProposal? {
        dropping = target(at: info.location.y)
        return DropProposal(operation: dropping == nil ? .forbidden : .copy)
    }

    func dropExited(info _: DropInfo) {
        dropping = nil
    }

    func performDrop(info: DropInfo) -> Bool {
        let target = target(at: info.location.y)
        dropping = nil
        guard let target else { return false }
        info.loadPlainText(bugReporter: bugReporter, failed: failed) {
            dropped in
            drop(dropped, target)
        }
        return true
    }
}

/// The top and bottom of a drawn row in the list's space.
private struct PlaylistRowSpan: Equatable {
    let minY: CGFloat
    let maxY: CGFloat

    init(_ frame: CGRect) {
        minY = frame.minY
        maxY = frame.maxY
    }

    var midY: CGFloat { (minY + maxY) / 2 }
    var height: CGFloat { maxY - minY }
}

/// Each drawn row's span in the list's space, by position id.
private struct PlaylistEntrySpansKey: PreferenceKey {
    static let defaultValue: [String: PlaylistRowSpan] = [:]

    static func reduce(
        value: inout [String: PlaylistRowSpan],
        nextValue: () -> [String: PlaylistRowSpan]
    ) {
        value.merge(nextValue()) { $1 }
    }
}

/// One entry of a playlist: double-clicking plays the playlist from it, and
/// its track menu plays the playlist from it and takes it out of the playlist
/// when `remove` is given. The person picks entries together, and, where the
/// playlist is not theirs to move, drags them out.
private struct PlaylistEntryRow: View {
    let entry: BridgePlaylistEntryRow
    /// The entry's number in the playlist, or nil to draw none.
    let number: UInt64?
    /// Where the row is in the owner's drag of an entry.
    let lift: MacTrackRow.Lift
    /// The playlist, which core reads the order of its tracks from.
    let list: BridgeTrackList
    /// Whether the row drags its track out, which the owner's rows give up
    /// to their move.
    let drags: Bool
    let play: () -> Void
    let remove: (() -> Void)?

    @Environment(\.listedTrackActions)
    private var actions
    @Environment(PlaybackStore.self)
    private var playbackStore

    @State
    private var hovering = false

    var body: some View {
        MacTrackRow(
            listed: entry.track,
            lead: .hanging(
                text: number.map { String($0) },
                width: MacPlaylistPage.numberWidth
            ),
            isCurrent: playbackStore.nowPlaying.trackId == entry.track.trackId,
            hover: hovering,
            picked: actions.picks.contains(entry.track.trackId),
            lift: lift
        )
        .onHover { hovering = $0 }
        .onTapGesture(count: 2, perform: play)
        .picksTrack(entry.track.trackId, in: list, drags: drags)
        .listedTrackMenu(
            entry.track,
            play: play,
            removal: remove.map { .fromPlaylist($0) },
            picksIn: list
        )
    }
}

/// The copy of an entry's row that follows the pointer while the owner drags
/// the entry: the row drawn as dragged, which plays, picks, drags and opens
/// no menu.
private struct PlaylistEntryCopy: View {
    let entry: BridgePlaylistEntryRow

    @Environment(\.listedTrackActions)
    private var actions
    @Environment(PlaybackStore.self)
    private var playbackStore

    var body: some View {
        MacTrackRow(
            listed: entry.track,
            lead: .hanging(
                text: String(entry.number),
                width: MacPlaylistPage.numberWidth
            ),
            isCurrent: playbackStore.nowPlaying.trackId == entry.track.trackId,
            hover: false,
            picked: actions.picks.contains(entry.track.trackId),
            lift: .dragging
        )
    }
}
