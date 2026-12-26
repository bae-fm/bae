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

    @State
    private var commands = QueueCommands()
    @State
    private var rows = IosKeptListRows<QueueRowID>()
    @State
    private var upNextDrop = LaneDrop()
    @State
    private var playingFromDrop = LaneDrop()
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
            .keepsTopListRow(
                rows,
                shown: {
                    IosShownListRows(
                        list: playbackStore.upcomingEpoch,
                        movedBy: playbackStore.upcomingTopRowMovedBy,
                        revision: QueueRevision(
                            upNext: playbackStore.manualQueue.map(\.entryId),
                            upNextCount: playbackStore.upNextCount,
                            upcoming: playbackStore.upcomingRevision,
                            upNextMovesEnded: upNextDrop.movesEnded,
                            playingFromMovesEnded: playingFromDrop.movesEnded
                        )
                    )
                },
                keep: { playbackStore.showUpcomingTopRow($0, kept: $1) },
                place: place(of:),
                listPlace: listPlace(of:)
            )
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

    // periphery:ignore - compared, never read.
    /// What changes when a lane's rows do.
    private struct QueueRevision: Equatable {
        let upNext: [String]
        let upNextCount: UInt32
        let upcoming: UInt64
        /// A move that returns takes its gap away, whether core stored it or
        /// not. A move that starts changes none of the rows on screen: the
        /// `List` has put the row where the person dropped it.
        let upNextMovesEnded: Int
        let playingFromMovesEnded: Int
    }

    /// The place of `row`, one above what's playing from, among the queue's
    /// rows as they are now, from Now playing down, or nil once it has left.
    private func place(of row: QueueRowID) -> Int? {
        switch row {
        case .nowPlaying:
            return 0
        case .unread(.manual, let place):
            return 1 + place
        case .entry(.manual, let id):
            return playbackStore.manualQueue.firstIndex { $0.entryId == id }.map { 1 + $0 }
        case .unread(.context, _), .entry(.context, _), .left, .heading:
            return nil
        }
    }

    /// The place among the queue's rows of `place` in what's playing from, or
    /// nil past its end.
    private func listPlace(of place: Int) -> Int? {
        place < playbackStore.upcomingStackCount
            ? 1 + playbackStore.manualQueue.count + place : nil
    }

    @ViewBuilder
    private var nowPlaying: some View {
        if let track = playbackStore.nowPlaying.nowPlayingTrack {
            IosListHeading(Text("Now playing"))
                .queueListRow()
            NowPlayingQueueRow(track: track, opener: opener)
                .keptListRow(id: .nowPlaying, .aboveList, in: rows)
                .queueListRow()
        }
    }

    @ViewBuilder
    private var upNext: some View {
        if playbackStore.upNextCount > 0 {
            Section {
                QueueLaneRows(
                    lane: .manual,
                    opener: opener,
                    commands: commands,
                    drop: upNextDrop,
                    rows: rows
                )
            } header: {
                UpNextHeading(commands: commands)
                    .keptListRow(id: .heading(.manual), .pinnedHeading, in: rows)
                    .queueListRow()
            }
        }
    }

    @ViewBuilder
    private var playingFrom: some View {
        if let context = playbackStore.queueContext, playbackStore.upcomingStackCount > 0 {
            Section {
                QueueLaneRows(
                    lane: .context,
                    opener: opener,
                    commands: commands,
                    drop: playingFromDrop,
                    rows: rows
                )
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
                .keptListRow(id: .heading(.context), .pinnedHeading, in: rows)
                .queueListRow()
            }
        }
    }
}

/// The rows of one lane of the queue. A row's identity is its entry's, so the
/// row keeps its view when the rows above it leave. A pending drop presents
/// the lifted entry in the gap that received it, and its source row leaves the
/// space to the drop. Neither a changed count nor a different window of rows
/// can make us lose the lifted entry.
private struct QueueLaneRows: View {
    @CountsBody(QueueLaneRows.self)
    private var countsBody

    let lane: BridgeQueueLane
    let opener: TrackMenuOpener
    let commands: QueueCommands
    let drop: LaneDrop
    let rows: IosKeptListRows<QueueRowID>

    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Queue.self)
    private var queue
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports

    @State
    private var lift = QueueLift()

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        let movedBy = movedBy
        ForEach(slots(movedBy: movedBy)) { slot in
            Group {
                switch slot.content {
                case .gap(let entry), .entry(let entry, _):
                    QueuedTrack(
                        entry: entry,
                        opener: opener,
                        dragging: slot.isGap,
                        commands: commands
                    )
                case .unread:
                    IosQueuePlaceholderRow()
                case .left:
                    EmptyView()
                }
            }
            .keptListRow(id: slot.id, kind(of: slot, movedBy: movedBy), in: rows)
            .queueListRow()
            .moveDisabled(slot.entry == nil)
            .itemProvider(drop.move == nil ? slot.entry.map(lifting) : nil)
            .task(
                id: UpcomingHold(
                    epoch: lane == .context ? playbackStore.upcomingEpoch : nil,
                    index: slot.place
                )
            ) {
                if lane == .context, let place = slot.place {
                    await playbackStore.holdUpcoming(at: place)
                }
            }
        }
        .onTrackMove(perform: drop.move == nil ? { from, to in move(from: from, to: to) } : nil)
    }

    // periphery:ignore - a `.task(id:)` identity: compared, never read.
    /// A row's hold on the tail's list, which starts again when a new list
    /// replaces it.
    private struct UpcomingHold: Hashable {
        let epoch: LoadEpoch?
        let index: Int?
    }

    /// The lane's entries as the store has them now.
    private var entries: LaneEntries {
        switch lane {
        case .manual:
            let rows = playbackStore.manualQueue
            return LaneEntries(count: rows.count) { rows[safe: $0] }
        case .context:
            let window = playbackStore.upcomingWindow
            return LaneEntries(count: playbackStore.upcomingStackCount) { window?.row(at: $0) }
        }
    }

    /// The list the lane's places are in; nil in Up next, which is read whole.
    private var list: LoadEpoch? {
        lane == .context ? playbackStore.upcomingEpoch : nil
    }

    /// How far down its list core has moved the lane's places, summed: Up next
    /// is read whole, and core moves none of its places so.
    private var movedBy: Int {
        lane == .context ? playbackStore.upcomingTopRowMovedBy : 0
    }

    /// The list's slots: the lane's entries, and while a drop is pending, the
    /// gap that received it, which moves with `movedBy` since the drop. A list
    /// that replaced the drop's sums from 0, so there the gap keeps its place.
    private func slots(movedBy: Int) -> some RandomAccessCollection<LaneSlot> {
        let entries = entries
        let drop = drop.move
        let list = list
        let gap = drop.map { move in
            let place =
                move.list == list
                ? move.gap.row(movedBy: movedBy) : move.gap.row
            return min(place, entries.count)
        }
        return (0..<entries.count + (drop == nil ? 0 : 1)).lazy
            .map { slot -> LaneSlot.Content in
                if let drop, slot == gap { return .gap(drop.entry) }
                let place = slot > (gap ?? entries.count) ? slot - 1 : slot
                guard let entry = entries.at(place) else { return .unread(place: place) }
                return entry.entryId == drop?.entry.entryId
                    ? .left : .entry(entry, place: place)
            }
            .map { LaneSlot(lane: lane, content: $0) }
    }

    private func kind(of slot: LaneSlot, movedBy: Int) -> IosKeptListRow {
        switch slot.content {
        case .gap, .left:
            .dragged(ofList: lane == .context)
        case .entry(_, let place), .unread(let place):
            lane == .manual
                ? .aboveList
                : .ofList(DrawnListPlace(row: place, movedSince: movedBy))
        }
    }

    /// What the list runs as it lifts the row of `entry`: the drop moves that
    /// entry, wherever playback has moved the rows by then.
    private func lifting(_ entry: BridgeQueueEntry) -> () -> NSItemProvider? {
        { [lift] in
            lift.entry = entry
            return NSItemProvider()
        }
    }

    /// Move the lifted entry to `destination`, a place among the rows as they
    /// are now. SwiftUI's `source` can name another entry's row by now, so
    /// only the log reads it.
    private func move(from source: IndexSet, to destination: Int) {
        logger.debug(
            "A drop in the \(lane) lane from \(Array(source)) goes to \(destination)"
        )
        guard let entry = lift.entry else {
            // The list lifts a row through `lifting`, so a drop always
            // follows one.
            commands.failure = DisplayError(
                logger.reportBug(
                    operation: "move a queued track",
                    detail: AppBug(
                        "a drop followed no lift, so the reorder sent nothing",
                        localDetail:
                            "a drop in the \(lane) lane to \(destination)"
                    ),
                    to: bugReports
                )
            )
            return
        }
        lift.entry = nil
        let entries = entries
        let entryId = entry.entryId
        let above = entries.at(destination - 1)?.entryId
        let below = entries.at(destination)?.entryId
        // The row stays where it is, or goes back when neither row beside
        // the gap has been read.
        guard above != entryId, below != entryId,
            let gap = bridgeQueueGap(above: above, below: below)
        else { return }
        let move = LaneMove(
            entry: entry,
            list: list,
            gap: DrawnListPlace(row: destination, movedSince: movedBy)
        )
        drop.start(move)
        commands.send(
            messages,
            "Reorder \(entryId)",
            finished: { drop.end(move) }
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

/// A lane's entries: how many it has, and the one at each place bae has read.
private struct LaneEntries {
    let count: Int
    let at: (Int) -> BridgeQueueEntry?
}

/// One slot of a lane's list.
private struct LaneSlot: Identifiable {
    enum Content {
        /// The gap of a pending drop, which shows the lifted entry.
        case gap(BridgeQueueEntry)
        /// The entry at `place` in the lane.
        case entry(BridgeQueueEntry, place: Int)
        /// A place in the lane whose entry bae has not read.
        case unread(place: Int)
        /// The row the lifted entry left, which draws nothing while its drop
        /// is pending.
        case left
    }

    let lane: BridgeQueueLane
    let content: Content

    var id: QueueRowID {
        switch content {
        case .gap(let entry), .entry(let entry, _): .entry(lane, entry.entryId)
        case .unread(let place): .unread(lane, place: place)
        case .left: .left
        }
    }

    var isGap: Bool {
        if case .gap = content {
            true
        }
        else {
            false
        }
    }

    /// The entry the slot shows, if it shows one.
    var entry: BridgeQueueEntry? {
        switch content {
        case .gap(let entry), .entry(let entry, _): entry
        case .unread, .left: nil
        }
    }

    /// The place in the lane whose row the slot reads, if it reads one.
    var place: Int? {
        switch content {
        case .entry(_, let place), .unread(let place): place
        case .gap, .left: nil
        }
    }
}

/// What tells a row of the queue apart from its other rows.
private enum QueueRowID: Hashable {
    /// The row of the track playing.
    case nowPlaying
    /// An entry's row in its lane, in the gap too while its drop is pending.
    case entry(BridgeQueueLane, String)
    /// A place in a lane whose entry bae has not read.
    case unread(BridgeQueueLane, place: Int)
    /// The row the lifted entry left.
    case left
    /// A lane's heading.
    case heading(BridgeQueueLane)
}

/// The entry of the row the list lifted last, which the drop moves. No view
/// reads it, so a lift runs no body.
private final class QueueLift {
    var entry: BridgeQueueEntry?
}

/// A lane's move on its way to core, which the lane draws until it returns.
@MainActor
@Observable
private final class LaneDrop {
    private(set) var move: LaneMove?
    /// How many moves the lane has stopped drawing.
    private(set) var movesEnded = 0

    func start(_ move: LaneMove) {
        self.move = move
    }

    /// Stop drawing `ended`, unless a later drop has taken its place.
    func end(_ ended: LaneMove) {
        guard move?.id == ended.id else { return }
        move = nil
        movesEnded += 1
    }
}

/// The queued entry and its destination while core handles a drop.
private struct LaneMove {
    let id = UUID()
    let entry: BridgeQueueEntry
    /// The list that `gap` is a place in.
    let list: LoadEpoch?
    let gap: DrawnListPlace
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
