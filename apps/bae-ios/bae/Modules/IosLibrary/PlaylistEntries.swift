import BaeKit
import BaeKitServices
import BaeKitStore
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
    let scroll: IosPageScroll

    @Environment(Library.self)
    private var library
    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.commandCount)
    private var commandCount

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.playlistId == rhs.playlistId && lhs.entries === rhs.entries
            && lhs.opener == rhs.opener && lhs.head === rhs.head
            && lhs.scroll === rhs.scroll
    }

    var body: some View {
        let yours = head.yours
        let rows = entries.visibleRows
        // The offsets a drop gives count the rows drawn here.
        let onMove: ((IndexSet, Int) -> Void)? =
            yours ? { move(in: rows, from: $0, to: $1) } : nil
        List {
            playlistHeader
                .iosPageHeader(scroll)
                .background { IosPageScrollAnchor(scroll: scroll) }
                .playlistListRow()
            ForEach(rows, id: \.positionId) { entry in
                row(entry, yours: yours)
                    .playlistListRow()
                    .moveDisabled(!yours)
            }
            .onTrackMove(perform: onMove)
        }
        .listStyle(.plain)
        .scrollContentBackground(.hidden)
        .environment(\.defaultMinListRowHeight, 0)
        .countsLayout(countsBody)
    }

    private var playlistHeader: some View {
        let playback = playback
        let playlistId = playlistId
        return PlaylistHeaderContainer(head: head) {
            playback.playPlaylist(playlistId, nil, false)
        }
    }

    private func row(_ entry: BridgePlaylistEntryRow, yours: Bool) -> some View {
        let positionId = entry.positionId
        return TrackRow(
            listed: entry.trackRow.track,
            opener: opener,
            current: entry.trackRow.current,
            remove: yours
                ? IosTrackRemoval(label: Text("Remove from playlist")) { remove(positionId) } : nil,
            tap: .plays {
                playback.playPlaylist(playlistId, positionId, false)
            }
        )
        .accessibilityActions {
            if yours, entry.canMoveUp {
                Button("Move up") { step(positionId, up: true) }
            }
            if yours, entry.canMoveDown {
                Button("Move down") { step(positionId, up: false) }
            }
        }
    }

    private func move(in rows: [BridgePlaylistEntryRow], from: IndexSet, to destination: Int) {
        guard let move = entries.drop(in: rows, from: from, to: destination) else { return }
        entries.write(
            move,
            playlistId: playlistId,
            writes: library.playlistWrites,
            messages: messages,
            counting: commandCount
        )
    }

    private func step(_ positionId: String, up: Bool) {
        guard let move = entries.step(positionId, up: up) else { return }
        entries.write(
            move,
            playlistId: playlistId,
            writes: library.playlistWrites,
            messages: messages,
            counting: commandCount
        )
    }

    private func remove(_ positionId: String) {
        let writes = library.playlistWrites
        messages.perform("remove entry \(positionId) from playlist \(playlistId)") {
            try await writes.removeEntry(playlistId, positionId)
        }
    }
}

/// The playlist's header, read from its head where the page draws it.
private struct PlaylistHeaderContainer: View {
    @CountsBody(PlaylistHeaderContainer.self)
    private var countsBody

    let head: PlaylistPageHead
    let play: () -> Void

    var body: some View {
        Group {
            if let summary = head.presentation {
                IosPlaylistHeader(
                    name: summary.card.name,
                    cover: summary.card.cover,
                    owner: summary.owner,
                    play: play
                ) {
                    PlaylistFactsContainer(head: head)
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The header's facts, which change apart from its picture and name.
private struct PlaylistFactsContainer: View {
    @CountsBody(PlaylistFactsContainer.self)
    private var countsBody

    let head: PlaylistPageHead

    var body: some View {
        Group {
            if let summary = head.facts {
                IosPlaylistFacts(
                    line: FactList.joined([
                        summary.card.trackCount.localizedLine, summary.totalDuration?.text,
                    ]),
                    sharing: summary.headerSharing
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// The error of a refused delete, with Retry and Details, under the bar, where
/// the person sees it however far the list has scrolled.
struct PlaylistDeleteFailureNotice: View {
    @CountsBody(PlaylistDeleteFailureNotice.self)
    private var countsBody

    let playlistId: String
    let options: PlaylistOptions

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.commandCount)
    private var commandCount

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
                            dismiss: failure.dismiss,
                            counting: commandCount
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
        guard let pending, let moved = stored.first(where: { $0.positionId == pending.entry })
        else { return stored }
        guard var placed = pending.beside.order(stored, moving: moved) else {
            return stored
        }
        // Core's move flags describe the stored order, so the order the move
        // places carries the flags its own ends give.
        for index in placed.indices {
            placed[index].canMoveUp = index > placed.startIndex
            placed[index].canMoveDown = index < placed.endIndex - 1
        }
        return placed
    }

    func receive(_ answer: DetailReadState<[BridgePlaylistEntryRow]>) {
        // A move that waits for a read has stopped the old subscription and
        // started another, so this answer comes after the move's write.
        updateRows(answer: answer, placing: pending?.awaitingRead == true ? nil : pending)
        let status = PlaylistReadStatus(answer)
        if status != self.status { self.status = status }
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
            by: {
                $0.positionId == $1.positionId && $0.trackRow == $1.trackRow
                    && $0.canMoveUp == $1.canMoveUp && $0.canMoveDown == $1.canMoveDown
            }
        ) {
            update()
        }
        else {
            withMutation(keyPath: \.visibleRows, update)
        }
    }

    /// The move a drop asks for, whose offsets count `rows`, the rows the
    /// list drew.
    func drop(in rows: [BridgePlaylistEntryRow], from offsets: IndexSet, to destination: Int)
        -> Move?
    {
        guard offsets.count == 1, let from = offsets.first,
            rows.indices.contains(from), (0...rows.count).contains(destination)
        else {
            logger.warning(
                "Ignored playlist drop from \(String(describing: offsets)) to \(destination) with \(rows.count) entries"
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
            logger.debug(
                "Ignored move of playlist entry \(rows[from].positionId) from \(from) to \(to) while a move is pending"
            )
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

    func write(
        _ move: Move,
        playlistId: String,
        writes: PlaylistWrites,
        messages: SessionMessages,
        counting commandCount: UnansweredCount?
    ) {
        UnansweredCommand.task(counting: commandCount) { [self] in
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
