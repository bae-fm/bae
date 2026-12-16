import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("PlaylistEntries")

/// The playlist's header and entry rows. The list observes the visible order,
/// and each row reads the entry at its position id.
struct PlaylistEntries: View, Equatable {
    @CountsBody(PlaylistEntries.self)
    private var countsBody

    let playlistId: String
    let yours: Bool
    let entries: PlaylistEntryList
    let opener: TrackMenuOpener
    let head: PlaylistPageHead
    let options: PlaylistOptions
    let scroll: IosPageScroll

    @Environment(Library.self)
    private var library
    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.playlistId == rhs.playlistId && lhs.yours == rhs.yours
            && lhs.entries === rhs.entries && lhs.opener == rhs.opener && lhs.head === rhs.head
            && lhs.options === rhs.options && lhs.scroll === rhs.scroll
    }

    var body: some View {
        let onMove: ((IndexSet, Int) -> Void)? = yours ? { move(from: $0, to: $1) } : nil
        List {
            header.playlistListRow()
            ForEach(entries.order, id: \.self) { positionId in
                if let entry = entries.entry(positionId) {
                    row(entry)
                        .playlistListRow()
                        .moveDisabled(!yours)
                }
            }
            .onMove(perform: onMove)
        }
        .listStyle(.plain)
        .scrollContentBackground(.hidden)
        .environment(\.defaultMinListRowHeight, 0)
        .countsLayout(countsBody)
    }

    private var header: some View {
        // The notice and header scroll away together under the bar's title.
        VStack(spacing: 0) {
            deleteFailureNotice
            IosPlaylistHeader(head: head).equatable()
        }
        .iosPageHeader(scroll)
        .background { IosPageScrollAnchor(scroll: scroll) }
    }

    @ViewBuilder
    private var deleteFailureNotice: some View {
        if let failure = options.deleteFailure {
            IosNotice(
                Text(verbatim: failure.error.line),
                tone: .danger,
                primary: IosNoticeButton(label: Text("Retry")) {
                    options.delete(
                        playlistId,
                        writes: library.playlistWrites,
                        dismiss: failure.dismiss
                    )
                },
                secondary: IosNoticeButton(label: Text("Details")) {
                    messages.show(failure.error)
                }
            )
            .padding(.top, ThemeSpace.related)
            .padding(.horizontal, ThemeSpace.edge)
        }
    }

    private func row(_ entry: BridgePlaylistEntryRow) -> some View {
        TrackRow(
            listed: entry.track,
            opener: opener,
            dragging: entries.movingEntry == entry.positionId,
            moves: yours,
            remove: yours
                ? IosTrackRemoval(label: Text("Remove from playlist")) {
                    remove(entry.positionId)
                } : nil,
            tap: .plays {
                playback.playPlaylist(playlistId, entry.positionId, false)
            }
        )
        .accessibilityActions {
            if yours, entry.canMoveUp {
                Button("Move up") { step(entry.positionId, up: true) }
            }
            if yours, entry.canMoveDown {
                Button("Move down") { step(entry.positionId, up: false) }
            }
        }
    }

    /// A drop: write the move to the place the dropped entry now has.
    private func move(from: IndexSet, to destination: Int) {
        guard let from = from.first, entries.order.indices.contains(from),
            (0...entries.order.count).contains(destination)
        else { return }
        logger.debug("A drop moves the entry at \(from) to \(destination)")
        var order = entries.order
        order.move(fromOffsets: [from], toOffset: destination)
        place(entries.order[from], in: order)
    }

    /// VoiceOver's Move up or Move down: one place up or down.
    private func step(_ positionId: String, up: Bool) {
        var order = entries.order
        guard let from = order.firstIndex(of: positionId) else { return }
        let to = up ? from - 1 : from + 1
        guard order.indices.contains(to) else { return }
        order.swapAt(from, to)
        place(positionId, in: order)
    }

    /// Write `positionId`'s move to its place in `order`: after the entry
    /// it now follows, or before the one it precedes when it went first.
    private func place(_ positionId: String, in order: [String]) {
        guard let at = order.firstIndex(of: positionId), order.count > 1,
            order != entries.order
        else { return }
        let beside: BridgeBesideEntry =
            at > 0
            ? .after(positionId: order[at - 1])
            : .before(positionId: order[at + 1])
        hold(order, writing: positionId, to: .beside(place: beside))
    }

    /// Keep the drop in place until the read can show where core put it.
    private func hold(_ order: [String], writing positionId: String, to place: BridgeEntryPlace) {
        let writes = library.playlistWrites
        let move = entries.beginMove(positionId, order: order)
        Task {
            do {
                try await writes.moveEntry(playlistId, positionId, place)
                entries.completeMove(move)
            }
            catch {
                logger.error("move entry \(positionId) failed: \(String(reflecting: error))")
                messages.show(error)
                entries.finishMove(move)
            }
        }
    }

    private func remove(_ positionId: String) {
        let writes = library.playlistWrites
        messages.perform("remove entry \(positionId) from playlist \(playlistId)") {
            try await writes.removeEntry(playlistId, positionId)
        }
    }
}

/// The rows delivered by the playlist query and the order shown during a move.
@MainActor
@Observable
final class PlaylistEntryList {
    @ObservationIgnored
    private(set) var answer = DetailReadState<[BridgePlaylistEntryRow]>.reading
    @ObservationIgnored
    private var indices: [String: Int] = [:]
    @ObservationIgnored
    private var pending: PendingMove?
    @ObservationIgnored
    weak var reader: KeyedDetailReader<[BridgePlaylistEntryRow], String>?

    private(set) var status = PlaylistReadStatus.reading
    private(set) var order: [String] = []
    private(set) var movingEntry: String?

    private var rows: [BridgePlaylistEntryRow] {
        access(keyPath: \.rows)
        return answer.value ?? []
    }

    func entry(_ id: String) -> BridgePlaylistEntryRow? {
        let rows = rows
        return indices[id].map { rows[$0] }
    }

    func receive(_ answer: DetailReadState<[BridgePlaylistEntryRow]>) {
        withMutation(keyPath: \.rows) {
            self.answer = answer
            indices = Dictionary(
                uniqueKeysWithValues: (answer.value ?? []).enumerated()
                    .map { ($0.element.positionId, $0.offset) }
            )
        }
        let status = PlaylistReadStatus(answer)
        if status != self.status { self.status = status }
        if pending?.refreshing == true {
            pending = nil
            movingEntry = nil
        }
        showOrder()
    }

    /// Show the drop while core writes it.
    func beginMove(_ entry: String, order: [String]) -> UUID {
        let id = UUID()
        pending = PendingMove(id: id, before: storedOrder, order: order)
        movingEntry = entry
        showOrder()
        return id
    }

    /// If the read still shows the order before the write, ask for a fresh
    /// answer before removing the proposed order.
    func completeMove(_ id: UUID) {
        guard let pending, pending.id == id else { return }
        if status == .available, storedOrder == pending.before, let reader {
            self.pending?.refreshing = true
            reader.retry()
        }
        else {
            finishMove(id)
        }
    }

    func finishMove(_ id: UUID) {
        guard pending?.id == id else { return }
        pending = nil
        if movingEntry != nil { movingEntry = nil }
        showOrder()
    }

    private func showOrder() {
        let stored = storedOrder
        let visible: [String]
        if let pending {
            let moved = Set(pending.order)
            visible =
                pending.order.filter { indices[$0] != nil }
                + stored.filter { !moved.contains($0) }
        }
        else {
            visible = stored
        }
        if order != visible { order = visible }
    }

    private var storedOrder: [String] {
        (answer.value ?? []).map(\.positionId)
    }

    private struct PendingMove {
        let id: UUID
        let before: [String]
        let order: [String]
        var refreshing = false
    }
}

extension View {
    /// A row of the playlist's list as the page draws it: edge to edge, with
    /// no separator or fill of the list's own.
    fileprivate func playlistListRow() -> some View {
        listRowInsets(EdgeInsets())
            .listRowSeparator(.hidden)
            .listRowBackground(Color.clear)
    }
}
