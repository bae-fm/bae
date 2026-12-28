import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import SwiftUI
import UniformTypeIdentifiers

/// A playlist's entries in order, each with the track menu. The playlist's owner moves an entry by dragging its row: the row
/// stays in place and dims, a copy follows the pointer, and a line marks the
/// edge of the row the entry would go beside; letting go writes the move.
/// Tracks or albums dragged from the window over the owner's rows draw the
/// same line, and letting go of them writes them in at that place; with no
/// entries, the list takes them at its top.
struct PlaylistEntryList: View {
    @CountsBody(PlaylistEntryList.self)
    private var countsBody

    let playlistId: String
    /// Whether the playlist is the person's own, which lets them change it.
    let yours: Bool
    let empty: Bool
    let entries: [BridgePlaylistEntryRow]
    let play: (BridgePlaylistEntryRow) -> Void
    let remove: (BridgePlaylistEntryRow) -> Void
    /// Move the entry `positionId` to `place`, where core finds the entry's
    /// new place in the playlist, returning when the write returns.
    let move: (_ positionId: String, _ place: BridgeEntryPlace) async -> Void
    /// Put what `dropped` names at `place`, each string an album drag's
    /// payload or a track's id, returning when the write returns.
    let insert: (_ dropped: [String], _ place: BridgeInsertPlace) async -> Void
    /// The owner's drag of an entry, which also keeps the rows' places. It is
    /// the list's state, so it ends with the list: SwiftUI cancels a drag's
    /// gesture with no `onEnded` when it removes the list. A test hands the
    /// list one it drives.
    @State
    var reorder = PlaylistReorderDrag()

    @Environment(\.commandCount)
    private var commandCount
    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.listedTrackActions)
    private var listedTrackActions

    /// The order the list wrote, which it draws until the last move's write
    /// returns. Then the list draws the playlist's rows, in the order the
    /// library stores.
    @State
    private var held: HeldWhileWriting<[String]>?
    /// The drag from the window that the pointer holds over the list.
    @State
    private var dropping: PlaylistWindowDrag?
    /// Where the list wrote dropped tracks, which it marks until the write
    /// returns and the playlist's rows hold them.
    @State
    private var inserting: PlaylistDropTarget?

    private static let space = "playlistEntries"
    /// The height of the place a list with no entries takes dropped tracks.
    private static let emptyDropHeight = ThemeSpace.page

    var body: some View {
        LazyVStack(spacing: 0) {
            ForEach(shown, id: \.positionId) { entry in
                // While a move's write runs, the numbers core gave the rows
                // no longer match the order drawn, so the rows draw none.
                PlaylistEntryRow(
                    entry: entry,
                    number: held == nil ? entry.number : nil,
                    lift: reorder.lifted?.entry.positionId == entry.positionId
                        ? .lifted : .resting,
                    list: .playlist(playlistId: playlistId),
                    drags: !yours,
                    play: { play(entry) },
                    remove: yours ? { @MainActor in remove(entry) } : nil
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
                    including: yours ? .all : .subviews
                )
            }
        }
        .coordinateSpace(name: Self.space)
        // A list with no entries keeps the page's width and a row's place,
        // where it takes dropped tracks.
        .frame(
            maxWidth: .infinity,
            minHeight: empty ? Self.emptyDropHeight : nil,
            alignment: .top
        )
        .onPreferenceChange(PlaylistEntrySpansKey.self) {
            reorder.rowSpans = $0
        }
        // SwiftUI takes the gesture off the rows of a playlist that stops
        // being the person's own and calls no `onEnded`, so the drag ends here.
        // The line for tracks dragged in goes too: no pointer move may follow.
        .onChange(of: yours) {
            if !yours {
                reorder.cancel()
                dropping?.target = nil
            }
        }
        .onDrop(
            of: [UTType.plainText],
            delegate: PlaylistDropDelegate(
                accepts: yours,
                empty: empty,
                reorder: reorder,
                dropping: $dropping,
                drop: drop,
                failed: { uiStore.showError($0) },
                bugReporter: bugReports,
                commandCount: commandCount
            )
        )
        // Each in its own overlay: two views of one overlay share a stack that
        // centers them, and the line's offset is from the list's top.
        .overlay(alignment: .topLeading) {
            insertLine(
                reorder.lifted?.target?.edge ?? inserting?.edge
                    ?? dropping?.target?.edge
            )
        }
        .overlay { floatingLayer }
        .countsLayout(countsBody)
    }

    /// Write what `dropped` names in at `target`, marking the place until the
    /// write returns.
    private func drop(_ dropped: [String], at target: PlaylistDropTarget) {
        inserting = target
        UnansweredCommand.task(counting: commandCount) {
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
        return held.value.compactMap { byId[$0] }
    }

    /// The person's drag of `entry`.
    private func dragGesture(_ entry: BridgePlaylistEntryRow) -> some Gesture {
        DragGesture(
            minimumDistance: ThemeSpace.inline,
            coordinateSpace: .named(Self.space)
        )
        .onChanged { value in
            reorder.move(
                entry,
                from: value.startLocation.y,
                to: value.location.y
            )
        }
        .onEnded { _ in
            guard let moved = reorder.end() else { return }
            let order = moved.target.order(moving: moved.entry, in: shown)
            HeldWhileWriting.start(&held, holding: order)
            UnansweredCommand.task(counting: commandCount) {
                await move(
                    moved.entry.positionId,
                    .beside(place: moved.target.place)
                )
                // An earlier write's return leaves a later drop's order drawn.
                HeldWhileWriting.end(&held)
            }
        }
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
            row: reorder.lifted.map { drag in
                FloatingRowLayer.Row(
                    id: drag.entry.positionId,
                    content: AnyView(
                        PlaylistEntryCopy(entry: drag.entry)
                            .environment(
                                \.listedTrackActions,
                                listedTrackActions
                            )
                    ),
                    height: drag.height,
                    top: reorder.pointerY - drag.grab,
                    settlingTop: nil
                )
            },
            pointer: reorder.floating,
            onSettled: {}
        )
        .allowsHitTesting(false)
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

/// A drag of tracks or albums from the window, from when it comes over the
/// list until it leaves the list or the person lets go of it.
private struct PlaylistWindowDrag {
    /// Where the tracks would go, or nil where the list takes none.
    var target: PlaylistDropTarget?
}

/// Tracks and albums dragged in from the window over the playlist's rows:
/// while they are held over a row, or over a list with no entries,
/// `dropping` has where they would go, and letting go hands their strings and
/// that place to `drop`. Only an owner's list `accepts` them.
private struct PlaylistDropDelegate: DropDelegate {
    let accepts: Bool
    /// Whether the playlist has no entries, so its start is the one place.
    let empty: Bool
    /// Has each drawn row's span, in the list's space, where the drop's
    /// location is too.
    let reorder: PlaylistReorderDrag
    @Binding
    var dropping: PlaylistWindowDrag?
    let drop: (_ dropped: [String], _ target: PlaylistDropTarget) -> Void
    /// Shows that a drop's items failed to load.
    let failed: @MainActor (DisplayError) -> Void
    /// Where a drop's items that fail to load are reported as a bug.
    let bugReporter: BugReports
    /// Where a drop counts while its items load.
    let commandCount: UnansweredCount?

    /// Where tracks at `y` would go: nowhere on a list that accepts none.
    private func target(at y: CGFloat) -> PlaylistDropTarget? {
        // The playlist can change owners after `validateDrop` answered.
        guard accepts else { return nil }
        if empty {
            return .start
        }
        return PlaylistEntryTarget(at: y, over: reorder.rowSpans)
            .map { .beside($0) }
    }

    func validateDrop(info: DropInfo) -> Bool {
        accepts && info.hasItemsConforming(to: [UTType.plainText])
    }

    func dropEntered(info: DropInfo) {
        dropping = PlaylistWindowDrag(target: target(at: info.location.y))
    }

    func dropUpdated(info: DropInfo) -> DropProposal? {
        let target = target(at: info.location.y)
        // macOS 27.0 updates a drag once more after its drop.
        dropping?.target = target
        return DropProposal(operation: target == nil ? .forbidden : .copy)
    }

    func dropExited(info _: DropInfo) {
        dropping = nil
    }

    func performDrop(info: DropInfo) -> Bool {
        let target = target(at: info.location.y)
        dropping = nil
        guard let target else { return false }
        info.loadPlainText(
            counting: commandCount,
            bugReporter: bugReporter,
            failed: failed
        ) { dropped in
            drop(dropped, target)
        }
        return true
    }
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
private struct PlaylistEntryRow: View, Equatable {
    @CountsBody(PlaylistEntryRow.self)
    private var countsBody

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
    let remove: (@MainActor () -> Void)?

    @Environment(\.listedTrackActions)
    private var actions

    @State
    private var hovering = false

    /// Whether the row shows what `other` shows. A row's actions act on its
    /// entry through the list's services, which stay while the list shows, so
    /// two rows of the same values act alike, and SwiftUI runs no body for a
    /// row whose values stay when the list runs its own.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.entry == rhs.entry && lhs.number == rhs.number
            && lhs.lift == rhs.lift && lhs.list == rhs.list
            && lhs.drags == rhs.drags
            && (lhs.remove == nil) == (rhs.remove == nil)
    }

    var body: some View {
        MacTrackRow(
            listed: entry.trackRow.track,
            lead: .hanging(
                text: number.map { String($0) },
                width: MacPlaylistPage.numberWidth
            ),
            current: entry.trackRow.current,
            hover: hovering,
            picked: actions.picks.contains(entry.trackRow.track.trackId),
            lift: lift
        )
        .onHover { hovering = $0 }
        .onTapGesture(count: 2, perform: play)
        .picksTrack(entry.trackRow.track.trackId, in: list, drags: drags)
        .listedTrackMenu(
            entry.trackRow.track,
            play: play,
            removal: remove.map { remove in .fromPlaylist { remove() } },
            picksIn: list
        )
        .countsLayout(countsBody)
    }
}

/// The copy of an entry's row that follows the pointer while the owner drags
/// the entry: the row drawn as dragged, which plays, picks, drags and opens
/// no menu.
private struct PlaylistEntryCopy: View {
    @CountsBody(PlaylistEntryCopy.self)
    private var countsBody

    let entry: BridgePlaylistEntryRow

    @Environment(\.listedTrackActions)
    private var actions

    var body: some View {
        MacTrackRow(
            listed: entry.trackRow.track,
            lead: .hanging(
                text: String(entry.number),
                width: MacPlaylistPage.numberWidth
            ),
            current: entry.trackRow.current,
            hover: false,
            picked: actions.picks.contains(entry.trackRow.track.trackId),
            lift: .dragging
        )
        .countsLayout(countsBody)
    }
}
