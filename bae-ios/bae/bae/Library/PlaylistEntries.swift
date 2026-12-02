import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("PlaylistEntries")

/// A playlist's page below its bar: `notice`, the playlist's head with
/// Play, then one row per entry, with its cover, title, credit line and
/// album, length, and its menu: Play next, Add to queue, Add to playlist…
/// while the person can make playlists, Credits, and Remove from playlist for the
/// owner. The owner moves an entry by a long press and a drop, or with
/// VoiceOver's Move up and Move down; the page draws the order it wrote
/// until the write returns, then the playlist as stored, so a failed move
/// puts the row back.
struct PlaylistEntries<Notice: View>: View {
    let detail: BridgePlaylistDetail
    let canAddToPlaylists: Bool
    let onAddToPlaylist: (_ trackId: String) -> Void
    let onCredits: (_ trackId: String) -> Void
    let notice: Notice

    @Environment(Library.self)
    private var library
    @Environment(Playback.self)
    private var playback
    @Environment(Queue.self)
    private var queue
    @Environment(SessionMessages.self)
    private var messages
    /// The order the page wrote, by entry, drawn until the write returns.
    @State
    private var held: [String]?

    init(
        detail: BridgePlaylistDetail,
        canAddToPlaylists: Bool,
        onAddToPlaylist: @escaping (_ trackId: String) -> Void,
        onCredits: @escaping (_ trackId: String) -> Void,
        @ViewBuilder notice: () -> Notice
    ) {
        self.detail = detail
        self.canAddToPlaylists = canAddToPlaylists
        self.onAddToPlaylist = onAddToPlaylist
        self.onCredits = onCredits
        self.notice = notice()
    }

    var body: some View {
        let yours = detail.summary.yours
        let onMove: ((IndexSet, Int) -> Void)? = yours ? { move(from: $0, to: $1) } : nil
        List {
            head
                .playlistListRow()
            ForEach(Array(shown.enumerated()), id: \.element.positionId) { index, entry in
                row(entry, first: index == 0)
                    .playlistListRow()
                    .moveDisabled(!yours)
            }
            .onMove(perform: onMove)
        }
        .listStyle(.plain)
        .scrollContentBackground(.hidden)
        .environment(\.defaultMinListRowHeight, 0)
    }

    /// `notice`, then the playlist's head with Play.
    private var head: some View {
        let summary = detail.summary
        return Group {
            notice
            IosPlaylistHeader(
                name: summary.name,
                owner: summary.owner,
                facts: FactList.joined([
                    summary.trackCount.localizedLine, summary.totalDuration?.text,
                ]),
                sharing: summary.headerSharing,
                cover: summary.cover
            ) {
                playback.playPlaylist(summary.id, nil, false)
            }
        }
    }

    /// The entries as drawn: the order the page wrote until its write
    /// returns, else the playlist's.
    private var shown: [BridgePlaylistEntryRow] {
        guard let held else { return detail.entries }
        let byId = Dictionary(uniqueKeysWithValues: detail.entries.map { ($0.positionId, $0) })
        return held.compactMap { byId[$0] }
    }

    private func row(_ entry: BridgePlaylistEntryRow, first: Bool) -> some View {
        let yours = detail.summary.yours
        return IosLibraryRow(
            title: entry.track.display.title,
            subtitle: FactList.joined([
                entry.track.display.artistLine.text, entry.track.display.albumTitle,
            ]),
            trailing: entry.track.durationLabel,
            art: .cover(entry.track.display.coverImage.map(ImageContent.libraryImage)),
            first: first,
            menu: IosLibraryRowMenu(
                name: Text("Options for \(entry.track.display.title)"),
                actions: menuActions(entry)
            )
        ) {
            playback.playPlaylist(detail.summary.id, entry.positionId, false)
        }
        .accessibilityActions {
            if yours, entry.canMoveUp {
                Button("Move up") { step(entry.positionId, up: true) }
            }
            if yours, entry.canMoveDown {
                Button("Move down") { step(entry.positionId, up: false) }
            }
        }
    }

    private func menuActions(_ entry: BridgePlaylistEntryRow) -> [IosLibraryRowAction] {
        var actions = [
            IosLibraryRowAction(label: Text("Play next")) { queue.addNext([entry.track.trackId]) },
            IosLibraryRowAction(label: Text("Add to queue")) {
                queue.addToQueue([entry.track.trackId])
            },
        ]
        if canAddToPlaylists {
            actions.append(
                IosLibraryRowAction(label: Text("Add to playlist…")) {
                    onAddToPlaylist(entry.track.trackId)
                }
            )
        }
        actions.append(
            IosLibraryRowAction(label: Text("Credits")) { onCredits(entry.track.trackId) }
        )
        if detail.summary.yours {
            actions.append(
                IosLibraryRowAction(label: Text("Remove from playlist"), destructive: true) {
                    remove(entry.positionId)
                }
            )
        }
        return actions
    }

    /// A drop: write the move to the place the dropped entry now has.
    private func move(from: IndexSet, to destination: Int) {
        guard let from = from.first else { return }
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
        let playlistId = detail.summary.id
        held = order
        Task {
            do {
                try await writes.moveEntry(playlistId, positionId, place)
            }
            catch {
                logger.error("move entry \(positionId) failed: \(String(reflecting: error))")
                messages.show(error)
            }
            held = nil
        }
    }

    private func remove(_ positionId: String) {
        let writes = library.playlistWrites
        let playlistId = detail.summary.id
        messages.perform("remove entry \(positionId) from playlist \(playlistId)") {
            try await writes.removeEntry(playlistId, positionId)
        }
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
