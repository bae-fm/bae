import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("PlaylistEntries")

/// A playlist's page below its bar: `notice`, the playlist's head with
/// Play, then one row per entry, with its cover, title, credit line and
/// album, length and the track menu, with Remove from playlist added for the
/// owner. The owner moves an entry by a long press and a drop, or with
/// VoiceOver's Move up and Move down; the page draws the order it wrote
/// until the write returns, then the playlist as stored, so a failed move
/// puts the row back.
struct PlaylistEntries<Notice: View>: View {
    @CountsBody(PlaylistEntries.self)
    private var countsBody

    let head: BridgePlaylistHead
    let entries: [BridgePlaylistEntryRow]
    let opener: TrackMenuOpener
    /// Tells the bar's title how tall the head is, and which scroll view the
    /// page is in.
    let scroll: IosPageScroll
    let notice: Notice

    @Environment(Library.self)
    private var library
    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages
    /// The move the page is writing: drawn until the write returns.
    @State
    private var pending: PendingMove?

    init(
        head: BridgePlaylistHead,
        entries: [BridgePlaylistEntryRow],
        opener: TrackMenuOpener,
        scroll: IosPageScroll,
        @ViewBuilder notice: () -> Notice
    ) {
        self.head = head
        self.entries = entries
        self.opener = opener
        self.scroll = scroll
        self.notice = notice()
    }

    var body: some View {
        let yours = head.summary.yours
        let onMove: ((IndexSet, Int) -> Void)? = yours ? { move(from: $0, to: $1) } : nil
        List {
            header
                .playlistListRow()
            ForEach(shown, id: \.positionId) { entry in
                row(entry)
                    .playlistListRow()
                    .moveDisabled(!yours)
            }
            .onMove(perform: onMove)
        }
        .listStyle(.plain)
        .scrollContentBackground(.hidden)
        .environment(\.defaultMinListRowHeight, 0)
        .countsLayout(countsBody)
    }

    /// `notice`, then the playlist's head with Play.
    private var header: some View {
        let summary = head.summary
        return VStack(spacing: 0) {
            notice
            IosPlaylistHeader(
                name: summary.card.name,
                owner: summary.owner,
                facts: FactList.joined([
                    summary.card.trackCount.localizedLine, summary.totalDuration?.text,
                ]),
                sharing: summary.headerSharing,
                cover: summary.card.cover
            ) {
                playback.playPlaylist(summary.card.id, nil, false)
            }
        }
        // The notice and the head scroll away together, so the bar's title
        // reaches full strength once both are gone.
        .iosPageHeader(scroll)
        .background { IosPageScrollAnchor(scroll: scroll) }
    }

    /// The entries as drawn: the order the page wrote until its write
    /// returns, else the playlist's.
    private var shown: [BridgePlaylistEntryRow] {
        guard let pending else { return entries }
        let byId = Dictionary(uniqueKeysWithValues: entries.map { ($0.positionId, $0) })
        return pending.order.compactMap { byId[$0] }
    }

    private func row(_ entry: BridgePlaylistEntryRow) -> some View {
        let yours = head.summary.yours
        return TrackRow(
            listed: entry.track,
            opener: opener,
            dragging: pending?.entry == entry.positionId,
            moves: yours,
            remove: yours
                ? IosTrackRemoval(label: Text("Remove from playlist")) {
                    remove(entry.positionId)
                } : nil,
            tap: .plays {
                playback.playPlaylist(head.summary.card.id, entry.positionId, false)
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
        guard let from = from.first else { return }
        logger.debug("A drop moves the entry at \(from) to \(destination)")
        var order = shown.map(\.positionId)
        order.move(fromOffsets: [from], toOffset: destination)
        place(shown[from].positionId, in: order)
    }

    /// VoiceOver's Move up or Move down: one place up or down.
    private func step(_ positionId: String, up: Bool) {
        var order = shown.map(\.positionId)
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
            order != shown.map(\.positionId)
        else { return }
        let beside: BridgeBesideEntry =
            at > 0
            ? .after(positionId: order[at - 1])
            : .before(positionId: order[at + 1])
        hold(order, writing: positionId, to: .beside(place: beside))
    }

    /// Draw `order` until the write of `positionId`'s move to `place`
    /// returns.
    private func hold(_ order: [String], writing positionId: String, to place: BridgeEntryPlace) {
        let writes = library.playlistWrites
        let playlistId = head.summary.card.id
        pending = PendingMove(order: order, entry: positionId)
        Task {
            do {
                try await writes.moveEntry(playlistId, positionId, place)
            }
            catch {
                logger.error("move entry \(positionId) failed: \(String(reflecting: error))")
                messages.show(error)
            }
            pending = nil
        }
    }

    private func remove(_ positionId: String) {
        let writes = library.playlistWrites
        let playlistId = head.summary.card.id
        messages.perform("remove entry \(positionId) from playlist \(playlistId)") {
            try await writes.removeEntry(playlistId, positionId)
        }
    }
}

/// A move of one entry on its way to core: the order the page drew for it,
/// and the entry moved, which draws raised.
private struct PendingMove {
    let order: [String]
    let entry: String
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
