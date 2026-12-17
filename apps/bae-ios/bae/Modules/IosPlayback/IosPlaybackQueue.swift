import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosLibrary
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosPlaybackQueue")

/// The queue sheet, from the playback store: Now playing with the playing
/// track, Up next with Clear, and what's playing from under its heading
/// with Clear and Shuffle. Each row is the track row with the track menu,
/// which has Remove from queue under it on a queued track. A tap on a row
/// skips to it and closes the sheet, and holding a row and moving the finger
/// moves it within its lane;
/// the drop is the one move, and the lane keeps the row where it was dropped
/// until the move returns. The tracks playing from are as long as what plays, so the sheet
/// reads the rows near those on screen and draws the rest as placeholders.
struct IosPlaybackQueue: View {
    @CountsBody(IosPlaybackQueue.self)
    private var countsBody

    @Environment(\.dismiss)
    private var dismiss
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        TrackMenuHost { opener in IosQueueSheet(opener: opener) }
            // A page a track's menu or its Credits opens shows under the
            // sheet, so the sheet closes first.
            .environment(
                \.openLibraryRoute,
                OpenLibraryRoute { route in
                    dismiss()
                    open(route)
                }
            )
            .countsLayout(countsBody)
    }
}

/// The queue sheet's list, with the opener of the track menus its rows have.
private struct IosQueueSheet: View {
    @CountsBody(IosQueueSheet.self)
    private var countsBody

    let opener: TrackMenuOpener

    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Queue.self)
    private var queue
    @Environment(BugReports.self)
    private var bugReports

    /// Each lane's move on its way to core, which the lane draws until it
    /// returns.
    @State
    private var moves: [BridgeQueueLane: LaneMove] = [:]
    @State
    private var commands = QueueCommands()
    @Environment(SessionMessages.self)
    private var messages
    @State
    private var retryRead = CancellableTaskSlot()

    /// A queue row's height: its cover and the space around it.
    private static var rowHeight: CGFloat {
        max(IosTrackRow.height, ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
    }

    var body: some View {
        IosSheet(Text("Queue"), end: .done) {
            List {
                if let failure = commands.failure {
                    IosNotice(
                        Text(verbatim: failure.line),
                        subtitle: failure.detail.map { Text(verbatim: $0) },
                        tone: .danger,
                        look: .quiet,
                        onDismiss: { commands.failure = nil }
                    )
                    .padding(.horizontal, ThemeSpace.edge)
                    .queueListRow()
                }
                nowPlaying
                upNext
                playingFrom
            }
            .listStyle(.plain)
            // The lane headings carry the board's space between lanes.
            .listSectionSpacing(.custom(0))
            .scrollContentBackground(.hidden)
            .environment(\.defaultMinListRowHeight, 0)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: { height in
                playbackStore.fitUpcoming(height: height, rowHeight: Self.rowHeight)
            }
        }
        .presentationDetents([.medium, .large])
        .castCodeSheet(shown: true)
        .task(
            id: UpcomingOpening(
                hasContext: playbackStore.queueContext != nil,
                shuffled: playbackStore.shuffled
            )
        ) {
            await playbackStore.showUpcoming(queue: queue)
        }
        .onDisappear {
            commands.end()
            moves.removeAll()
            retryRead.cancel()
        }
        .countsLayout(countsBody)
    }

    // periphery:ignore - a `.task(id:)` identity: compared, never read.
    /// The sheet opens the tail's list again when a context starts or
    /// shuffle changes.
    private struct UpcomingOpening: Hashable {
        let hasContext: Bool
        let shuffled: Bool
    }

    @ViewBuilder
    private var nowPlaying: some View {
        if let track = playbackStore.nowPlaying.nowPlayingTrack {
            IosListHeading(Text("Now playing"))
                .queueListRow()
            NowPlayingQueueRow(track: track, opener: opener)
                .queueListRow()
        }
    }

    @ViewBuilder
    private var upNext: some View {
        if playbackStore.upNextCount > 0 {
            Section {
                ForEach(manualRows, id: \.entryId) { entry in
                    row(entry)
                }
                .onTrackMove { from, to in move(in: .manual, from: from, to: to) }
            } header: {
                IosQueueSection(
                    Text("Up next"),
                    clear: (
                        Text("Clear up next"),
                        {
                            commands.send(messages, "Clear up next") {
                                try await queue.clearUpNext()
                            }
                        }
                    )
                )
                .queueListRow()
            }
        }
    }

    @ViewBuilder
    private var playingFrom: some View {
        if let context = playbackStore.queueContext, playbackStore.upcomingTotal > 0 {
            let total = playbackStore.upcomingTotal
            let shift = upcomingShift(total: total)
            Section {
                ForEach(0..<total, id: \.self) { index in
                    let source = shift?.source(of: index) ?? index
                    let entry = playbackStore.upcomingItem(at: source)
                    Group {
                        if let entry {
                            row(entry)
                        }
                        else {
                            IosQueuePlaceholderRow()
                                .queueListRow()
                        }
                    }
                    .moveDisabled(entry == nil)
                    .task(id: UpcomingHold(epoch: playbackStore.upcomingEpoch, index: source)) {
                        await playbackStore.holdUpcoming(at: source)
                    }
                }
                .onTrackMove { from, to in move(in: .context, from: from, to: to) }
                if let readFailure = playbackStore.upcomingFailure {
                    UpcomingFailureNotice(error: readFailure) {
                        retryRead.replace {
                            await playbackStore.retryUpcoming(queue: queue)
                        }
                    }
                    .queueListRow()
                }
            } header: {
                IosQueueSection(
                    Text(verbatim: context.heading),
                    clear: (
                        Text("Clear playing from"),
                        {
                            commands.send(messages, "Clear playing from") {
                                try await queue.clearPlayingFrom()
                            }
                        }
                    ),
                    shuffle: (playbackStore.shuffled, { queue.setShuffle($0) })
                )
                .queueListRow()
            }
        }
    }

    // periphery:ignore - a `.task(id:)` identity: compared, never read.
    /// A row's hold on the tail's list, which starts again when a new list
    /// replaces it.
    private struct UpcomingHold: Hashable {
        let epoch: LoadEpoch?
        let index: Int
    }

    private func row(_ entry: BridgeQueueEntry) -> some View {
        QueuedTrack(
            entry: entry,
            opener: opener,
            dragging: moves.values.contains { $0.entryId == entry.entryId },
            commands: commands
        )
        .queueListRow()
    }

    /// Up next's rows, with the move on its way drawn over them.
    private var manualRows: [BridgeQueueEntry] {
        var rows = playbackStore.manualQueue
        if let move = moves[.manual],
            let from = rows.firstIndex(where: { $0.entryId == move.entryId })
        {
            let entry = rows.remove(at: from)
            rows.insert(entry, at: min(move.to, rows.count))
        }
        return rows
    }

    /// Playback can advance before the move returns. Locate the entry in
    /// this delivery and leave the order alone if the entry has gone.
    private func upcomingShift(total: Int) -> UpcomingShift? {
        guard let move = moves[.context],
            let from = playbackStore.upcomingPosition(of: move.entryId),
            from < total
        else { return nil }
        let to = min(move.to, total - 1)
        return from == to ? nil : UpcomingShift(from: from, to: to)
    }

    private func move(in lane: BridgeQueueLane, from: IndexSet, to destination: Int) {
        guard let from = from.first else { return }
        logger.debug("A drop in the \(lane) lane moves the row at \(from) to \(destination)")
        let to = destination > from ? destination - 1 : destination
        guard to != from else { return }
        let entryId: String?
        switch lane {
        case .manual: entryId = manualRows[safe: from]?.entryId
        case .context:
            let shift = upcomingShift(total: playbackStore.upcomingTotal)
            entryId = playbackStore.upcomingItem(at: shift?.source(of: from) ?? from)?.entryId
        }
        guard let entryId else {
            // The sheet lifts only rows it has read, so a drop always names
            // one.
            let detail = "a drop in the \(lane) lane from \(from) found no row"
            logger.error("Reorder sent nothing: \(detail)")
            bugReports.report(operation: "move a queued track", detail: detail)
            commands.failure = DisplayError(
                BridgeError.Diagnostic(category: .internal, detail: detail)
            )
            return
        }
        let move = LaneMove(entryId: entryId, to: to)
        moves[lane] = move
        commands.send(
            messages,
            "Reorder \(entryId)",
            finished: {
                if moves[lane]?.id == move.id { moves[lane] = nil }
            }
        ) {
            let moved = try await queue.reorderEntry(entryId, lane, UInt64(to))
            if !moved {
                logger.debug("Reorder of \(entryId) moved nothing: the queue changed first")
            }
        }
    }

}

/// A count change resizes the lane before its updated entries arrive.
/// Give each row its entry and the sheet's stable command receiver.
private struct QueuedTrack: View {
    @CountsBody(QueuedTrack.self)
    private var countsBody

    let entry: BridgeQueueEntry
    let opener: TrackMenuOpener
    let dragging: Bool
    let commands: QueueCommands

    @Environment(Queue.self)
    private var queue
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        TrackRow(
            listed: entry.track,
            opener: opener,
            current: .never,
            dragging: dragging,
            remove: IosTrackRemoval(label: Text("Remove from queue")) {
                commands.send(messages, "Remove \(entry.entryId)") {
                    try await queue.removeEntry(entry.entryId)
                }
            },
            tap: .plays {
                commands.send(messages, "Skip to \(entry.entryId)", then: { dismiss() }) {
                    try await queue.skipToEntry(entry.entryId)
                }
            }
        )
    }
}

/// The sheet and its rows report command failures in the same notice.
@MainActor
@Observable
private final class QueueCommands {
    var failure: DisplayError?
    @ObservationIgnored
    private var commandAnswers: Set<UUID> = []

    func end() {
        commandAnswers.removeAll()
    }

    /// Send `command`, run `then` once it is done, and show why it failed
    /// in the sheet.
    func send(
        _ messages: SessionMessages,
        _ operation: String,
        then done: @escaping @MainActor () -> Void = {},
        finished: @escaping @MainActor () -> Void = {},
        _ command: @escaping @MainActor () async throws -> Void
    ) {
        failure = nil
        let id = UUID()
        commandAnswers.insert(id)
        messages.perform(
            operation,
            receive: { [weak self] result in
                guard let self, commandAnswers.remove(id) != nil else { return false }
                switch result {
                case .success: done()
                case .failure(let error): failure = DisplayError(error)
                }
                finished()
                return true
            },
            command
        )
    }
}

/// The queue's row of the playing track: a tap pauses or resumes it. A track
/// the library no longer holds shows its title alone, with no menu.
private struct NowPlayingQueueRow: View {
    @CountsBody(NowPlayingQueueRow.self)
    private var countsBody

    let track: BridgeNowPlayingTrack
    let opener: TrackMenuOpener

    @Environment(Playback.self)
    private var playback
    @Environment(PlaybackStore.self)
    private var playbackStore

    var body: some View {
        let play = { playback.playPause(for: playbackStore.nowPlaying) }
        let duration = DurationClock.text(track.track.durationMs.map(Int64.init))
        Group {
            switch track.display {
            case .library(let listed):
                let display = listed.display
                TrackRow(
                    track: TrackMenuTrack(
                        trackId: track.track.trackId,
                        releaseId: display.releaseId,
                        albumId: display.albumId
                    ),
                    opener: opener,
                    cover: .cover(display.coverImage.map(ImageContent.libraryImage)),
                    title: display.title,
                    line: display.creditAndAlbumLine,
                    duration: duration,
                    current: .always,
                    tap: .plays(play)
                )
            case .removed:
                IosTrackRow(
                    cover: .cover(nil),
                    title: track.display.title,
                    line: nil,
                    duration: duration,
                    indicators: { (true, false) },
                    menu: nil,
                    tap: play
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// The queued entry and its destination while core handles a drop.
private struct LaneMove {
    let id = UUID()
    let entryId: String
    let to: Int
}

/// The displacement of the rows in the latest upcoming list.
private struct UpcomingShift {
    let from: Int
    let to: Int

    /// The place before the move of the row drawn at `index` after it.
    func source(of index: Int) -> Int {
        if index == to { return from }
        if from < to, (from..<to).contains(index) { return index + 1 }
        if to < from, (to + 1...from).contains(index) { return index - 1 }
        return index
    }
}

extension Array {
    fileprivate subscript(safe index: Int) -> Element? {
        indices.contains(index) ? self[index] : nil
    }
}

extension View {
    /// A row of the queue's list as the sheet draws it: edge to edge, with
    /// no separator or fill of the list's own.
    fileprivate func queueListRow() -> some View {
        listRowInsets(EdgeInsets())
            .listRowSeparator(.hidden)
            .listRowBackground(Color.clear)
    }
}

/// A row of the tail the list has not read yet: the cover's tile and two
/// bars where the words go.
private struct IosQueuePlaceholderRow: View {
    @CountsBody(IosQueuePlaceholderRow.self)
    private var countsBody

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            RoundedRectangle(cornerRadius: ThemeRadius.artwork)
                .fill(Theme.missingArt)
                .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
            VStack(alignment: .leading, spacing: ThemeSpace.compact) {
                Capsule().fill(Theme.missingArt).frame(width: 140, height: 10)
                Capsule().fill(Theme.missingArt).frame(width: 90, height: 8)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.vertical, ThemeSpace.compact)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: IosTrackRow.height)
        .accessibilityHidden(true)
        .countsLayout(countsBody)
    }
}

/// The tail's failed read under the rows it read, with Details, which shows
/// its causes, and Retry, which reads the rows again.
private struct UpcomingFailureNotice: View {
    @CountsBody(UpcomingFailureNotice.self)
    private var countsBody

    let error: DisplayError
    let retry: () -> Void
    @State
    private var showsDetails = false

    var body: some View {
        VStack(spacing: ThemeSpace.related) {
            IosNotice(
                Text(verbatim: localizedCoreString("ui.queue.upcoming_failed")),
                tone: .danger,
                look: .centered,
                primary: IosNoticeButton(label: Text("Retry"), action: retry),
                secondary: IosNoticeButton(label: Text("Details")) {
                    showsDetails.toggle()
                }
            )
            if showsDetails {
                IosErrorDetails(error.detailText)
            }
        }
        .padding(.vertical, ThemeSpace.section)
        .padding(.horizontal, ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}
