import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import UIKit
import os.log

private let logger = Logger.bae("PlaylistEntries")

/// The playlist rows and their scrolling header.
struct PlaylistEntries: View, Equatable {
    @CountsBody(PlaylistEntries.self)
    private var countsBody

    let playlistId: String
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
        lhs.playlistId == rhs.playlistId && lhs.entries === rhs.entries
            && lhs.opener == rhs.opener && lhs.head === rhs.head
            && lhs.options === rhs.options && lhs.scroll === rhs.scroll
    }

    var body: some View {
        let yours = head.yours
        let onMove: ((IndexSet, Int) -> Void)? = yours ? { move(from: $0, to: $1) } : nil
        let rows = entries.visibleRows
        let first = rows.first?.positionId
        let last = rows.last?.positionId
        List {
            VStack(spacing: 0) {
                PlaylistDeleteFailureNotice(playlistId: playlistId, options: options)
                playlistHeader
            }
            .iosPageHeader(scroll)
            .background { IosPageScrollAnchor(scroll: scroll) }
            .playlistListRow()
            ForEach(rows, id: \.positionId) { entry in
                row(
                    entry,
                    yours: yours,
                    canMoveUp: entry.positionId != first,
                    canMoveDown: entry.positionId != last
                )
                .playlistListRow()
                .moveDisabled(!yours)
            }
            .onMove(perform: onMove)
        }
        .listStyle(.plain)
        .scrollContentBackground(.hidden)
        .environment(\.defaultMinListRowHeight, 0)
        #if DEBUG
        .background { DropInput(move: onMove).accessibilityHidden(true) }
        #endif
        .countsLayout(countsBody)
    }

    private var playlistHeader: some View {
        let head = head
        let playback = playback
        let playlistId = playlistId
        return IosPlaylistHeader(
            reading: {
                head.presentation.map {
                    IosPlaylistHeader.Subject(
                        name: $0.card.name,
                        cover: $0.card.cover,
                        owner: $0.owner
                    )
                }
            },
            facts: IosPlaylistFacts {
                guard let summary = head.facts else { return nil }
                return (
                    FactList.joined([
                        summary.card.trackCount.localizedLine, summary.totalDuration?.text,
                    ]),
                    summary.headerSharing
                )
            },
            play: { playback.playPlaylist(playlistId, nil, false) }
        )
    }

    private func row(
        _ entry: BridgePlaylistEntryRow,
        yours: Bool,
        canMoveUp: Bool,
        canMoveDown: Bool
    ) -> some View {
        let positionId = entry.positionId
        return TrackRow(
            listed: entry.track,
            opener: opener,
            moves: yours,
            remove: yours
                ? IosTrackRemoval(label: Text("Remove from playlist")) { remove(positionId) } : nil,
            tap: .plays {
                playback.playPlaylist(playlistId, positionId, false)
            }
        )
        .accessibilityActions {
            if yours, canMoveUp {
                Button("Move up") { step(positionId, up: true) }
            }
            if yours, canMoveDown {
                Button("Move down") { step(positionId, up: false) }
            }
        }
    }

    private func move(from: IndexSet, to destination: Int) {
        guard let move = entries.drop(from: from, to: destination) else { return }
        entries.write(
            move,
            playlistId: playlistId,
            writes: library.playlistWrites,
            messages: messages
        )
    }

    private func step(_ positionId: String, up: Bool) {
        guard let move = entries.step(positionId, up: up) else { return }
        entries.write(
            move,
            playlistId: playlistId,
            writes: library.playlistWrites,
            messages: messages
        )
    }

    private func remove(_ positionId: String) {
        let writes = library.playlistWrites
        messages.perform("remove entry \(positionId) from playlist \(playlistId)") {
            try await writes.removeEntry(playlistId, positionId)
        }
    }
}

#if DEBUG
extension PlaylistEntries {
    /// Gives the hosted test the same drop action that the list registers with SwiftUI.
    private struct DropInput: UIViewRepresentable {
        let move: ((IndexSet, Int) -> Void)?

        func makeUIView(context: Context) -> DropTarget {
            let target = DropTarget()
            target.isUserInteractionEnabled = false
            return target
        }

        func updateUIView(_ target: DropTarget, context: Context) {
            target.move = move
        }
    }

    final class DropTarget: UIView {
        fileprivate(set) var move: ((IndexSet, Int) -> Void)?
    }
}
#endif

struct PlaylistDeleteFailureNotice: View {
    @CountsBody(PlaylistDeleteFailureNotice.self)
    private var countsBody

    let playlistId: String
    let options: PlaylistOptions

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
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
        .countsLayout(countsBody)
    }

}

/// The query's rows and the position the person chose while a move runs.
@MainActor
@Observable
final class PlaylistEntryList {
    @ObservationIgnored
    private var answer = DetailReadState<[BridgePlaylistEntryRow]>.reading
    private(set) var status = PlaylistReadStatus.reading
    @ObservationIgnored
    private var pending: Move?
    let retry = DetailReadRetry()

    var visibleRows: [BridgePlaylistEntryRow] {
        access(keyPath: \.visibleRows)
        return rows(in: answer, placing: pending)
    }

    private func rows(
        in answer: DetailReadState<[BridgePlaylistEntryRow]>,
        placing pending: Move?
    ) -> [BridgePlaylistEntryRow] {
        guard let stored = answer.value else { return [] }
        guard let pending, let from = stored.firstIndex(where: { $0.positionId == pending.entry })
        else { return stored }
        var visible = stored
        let row = visible.remove(at: from)
        switch pending.beside {
        case .before(let id):
            guard let target = visible.firstIndex(where: { $0.positionId == id }) else {
                return stored
            }
            visible.insert(row, at: target)
        case .after(let id):
            guard let target = visible.firstIndex(where: { $0.positionId == id }) else {
                return stored
            }
            visible.insert(row, at: target + 1)
        }
        return visible
    }

    func receive(_ answer: DetailReadState<[BridgePlaylistEntryRow]>) {
        updateRows(answer: answer, placing: pending)
        let status = PlaylistReadStatus(answer)
        if status != self.status { self.status = status }
    }

    func finishAwaitingMove() {
        // The reader stops the old subscription before it starts the
        // post-write one. Its first answer ends the local placement.
        if pending?.awaitingRead == true { updateRows(answer: answer, placing: nil) }
    }

    private func updateRows(
        answer: DetailReadState<[BridgePlaylistEntryRow]>,
        placing move: Move?
    ) {
        func update() {
            self.answer = answer
            pending = move
        }
        let previous = rows(in: self.answer, placing: pending)
        let next = rows(in: answer, placing: move)
        if previous.elementsEqual(
            next,
            by: { $0.positionId == $1.positionId && $0.track == $1.track }
        ) {
            update()
        }
        else {
            withMutation(keyPath: \.visibleRows, update)
        }
    }

    func drop(from offsets: IndexSet, to destination: Int) -> Move? {
        guard let rows = answer.value, offsets.count == 1, let from = offsets.first,
            rows.indices.contains(from), (0...rows.count).contains(destination)
        else {
            logger.warning(
                "Ignored playlist drop from \(String(describing: offsets)) to \(destination) with \(self.answer.value?.count ?? 0) entries"
            )
            return nil
        }
        let to = destination > from ? destination - 1 : destination
        return beginMove(in: rows, from: from, to: to)
    }

    func step(_ positionId: String, up: Bool) -> Move? {
        guard let rows = answer.value,
            let from = rows.firstIndex(where: { $0.positionId == positionId })
        else {
            logger.debug("Ignored move of missing playlist entry \(positionId)")
            return nil
        }
        let to = up ? from - 1 : from + 1
        guard rows.indices.contains(to) else {
            logger.debug("Ignored move of playlist entry \(positionId) beyond the list")
            return nil
        }
        return beginMove(in: rows, from: from, to: to)
    }

    private func beginMove(in rows: [BridgePlaylistEntryRow], from: Int, to: Int) -> Move? {
        guard pending == nil else {
            logger.debug("Ignored playlist drop while a move is pending")
            return nil
        }
        guard from != to else { return nil }
        let target = rows[to].positionId
        let beside: BridgeBesideEntry =
            to < from ? .before(positionId: target) : .after(positionId: target)
        let move = Move(entry: rows[from].positionId, beside: beside)
        updateRows(answer: answer, placing: move)
        return move
    }

    func write(_ move: Move, playlistId: String, writes: PlaylistWrites, messages: SessionMessages)
    {
        Task {
            do {
                try await writes.moveEntry(playlistId, move.entry, .beside(place: move.beside))
                move.awaitingRead = true
                retry.send()
            }
            catch {
                logger.error("move entry \(move.entry) failed: \(String(reflecting: error))")
                messages.show(error)
                updateRows(answer: answer, placing: nil)
            }
        }
    }

    final class Move {
        let entry: String
        let beside: BridgeBesideEntry
        var awaitingRead = false

        init(entry: String, beside: BridgeBesideEntry) {
            self.entry = entry
            self.beside = beside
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
