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
    @Environment(\.commandCount)
    private var commandCount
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
                let rows = playbackStore.manualQueue
                laneRows(.manual, count: rows.count) { rows[$0] }
            } header: {
                UpNextHeading(commands: commands)
                    .queueListRow()
            }
        }
    }

    @ViewBuilder
    private var playingFrom: some View {
        if let context = playbackStore.queueContext, playbackStore.upcomingTotal > 0 {
            let total = playbackStore.upcomingTotal
            Section {
                laneRows(.context, count: total) { playbackStore.upcomingItem(at: $0) }
                if let readFailure = playbackStore.upcomingFailure {
                    UpcomingFailureNotice(error: readFailure) {
                        retryRead.replace(counting: commandCount) {
                            await playbackStore.retryUpcoming(queue: queue)
                        }
                    }
                    .queueListRow()
                }
            } header: {
                PlayingFromHeading(
                    heading: context.heading,
                    shuffled: playbackStore.shuffled,
                    commands: commands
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
        let index: Int?
    }

    /// A pending drop presents the lifted entry in the gap that received it.
    /// Its source row leaves the space to the drop. Neither a changed count
    /// nor a different window of rows can make us lose the lifted entry.
    private func laneRows(
        _ lane: BridgeQueueLane,
        count: Int,
        entryAt: @escaping (Int) -> BridgeQueueEntry?
    ) -> some View {
        let drop = moves[lane]
        let gap = drop.map { min($0.gap, count) }
        let slots = count + (drop == nil ? 0 : 1)
        return ForEach(0..<slots, id: \.self) { slot in
            let source = slot > (gap ?? count) ? slot - 1 : slot
            let lifted = gap == slot
            let entry = lifted ? drop?.entry : entryAt(source)
            Group {
                if let entry {
                    if lifted || entry.entryId != drop?.entry.entryId {
                        QueuedTrack(
                            entry: entry,
                            opener: opener,
                            dragging: lifted,
                            commands: commands
                        )
                    }
                }
                else {
                    IosQueuePlaceholderRow()
                }
            }
            .queueListRow()
            .moveDisabled(entry == nil)
            .task(
                id: UpcomingHold(
                    epoch: lane == .context ? playbackStore.upcomingEpoch : nil,
                    index: lifted ? nil : source
                )
            ) {
                if lane == .context, !lifted {
                    await playbackStore.holdUpcoming(at: source)
                }
            }
        }
        .onTrackMove(
            perform: drop == nil ? { from, to in move(in: lane, from: from, to: to) } : nil
        )
    }

    private func move(in lane: BridgeQueueLane, from: IndexSet, to destination: Int) {
        guard let from = from.first else { return }
        logger.debug("A drop in the \(lane) lane moves the row at \(from) to \(destination)")
        let entryAt: (Int) -> BridgeQueueEntry?
        switch lane {
        case .manual: entryAt = { playbackStore.manualQueue[safe: $0] }
        case .context: entryAt = { playbackStore.upcomingItem(at: $0) }
        }
        guard let entry = entryAt(from) else {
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
        let entryId = entry.entryId
        let above = entryAt(destination - 1)?.entryId
        let below = entryAt(destination)?.entryId
        // The row stays where it is, or goes back when neither row beside
        // the gap has been read.
        guard above != entryId, below != entryId,
            let gap = bridgeQueueGap(above: above, below: below)
        else { return }
        let move = LaneMove(entry: entry, gap: destination)
        moves[lane] = move
        commands.send(
            messages,
            "Reorder \(entryId)",
            finished: {
                if moves[lane]?.id == move.id { moves[lane] = nil }
            }
        ) {
            if try await queue.reorderEntry(entryId, gap) == nil {
                logger.debug("Reorder of \(entryId) moved nothing: the queue changed first")
            }
        }
    }

}

/// The heading of Up next, with Clear. It takes the sheet's stable command
/// receiver and no closure, so a move that runs the sheet leaves it as it was.
private struct UpNextHeading: View {
    @CountsBody(UpNextHeading.self)
    private var countsBody

    let commands: QueueCommands

    @Environment(Queue.self)
    private var queue
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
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
    }
}

/// The heading of what's playing from, with Clear and Shuffle. It takes the
/// values it shows and the sheet's stable command receiver, so a move that
/// runs the sheet leaves it as it was.
private struct PlayingFromHeading: View {
    @CountsBody(PlayingFromHeading.self)
    private var countsBody

    let heading: String
    let shuffled: Bool
    let commands: QueueCommands

    @Environment(Queue.self)
    private var queue
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        IosQueueSection(
            Text(verbatim: heading),
            clear: (
                Text("Clear playing from"),
                {
                    commands.send(messages, "Clear playing from") {
                        try await queue.clearPlayingFrom()
                    }
                }
            ),
            shuffle: (shuffled, { queue.setShuffle($0) })
        )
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
            // A queued entry is not the playing one, which the queue's own
            // row of the track playing shows.
            current: nil,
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
                    current: playbackStore.nowPlaying.currentTrackState,
                    tap: .plays(play)
                )
            case .removed:
                IosTrackRow(
                    cover: .cover(nil),
                    title: track.display.title,
                    line: nil,
                    duration: duration,
                    current: playbackStore.nowPlaying.currentTrackState,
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
    let entry: BridgeQueueEntry
    let gap: Int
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
                    .padding(.horizontal, ThemeSpace.edge)
            }
        }
        // The space a compact centred notice takes around its words, as the
        // board draws it; the notice sets its own at the sides.
        .padding(.vertical, ThemeSpace.group)
        .countsLayout(countsBody)
    }
}
