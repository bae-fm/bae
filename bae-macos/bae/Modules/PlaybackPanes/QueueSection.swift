import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI
import UniformTypeIdentifiers

// periphery:ignore
/// A row's hold task identity: the list the lane reads, so a new list
/// restarts the hold, and the absolute index.
private struct QueueRowLoadID: Hashable {
    let epoch: LoadEpoch?
    let index: Int
}

/// A row's `ForEach` identity: the entry id when loaded, so SwiftUI animates a
/// reorder, else the display slot. `sourceIndex` is the canonical index
/// `itemAt`/`loadRange` take; it differs from `displaySlot` only during a drag.
private struct QueueRowSlot: Identifiable {
    let id: String
    let displaySlot: Int
    let sourceIndex: Int
}

/// One queue lane (the manual "Up next" lane or the context) as a labelled
/// section of reorderable rows. `itemAt` returns `nil` for a row not yet read,
/// which shows a placeholder; each row the lazy stack draws asks the context
/// lane's list, through `holdRow`, to read the window around its index.
struct QueueSection: View {
    @CountsBody(QueueSection.self)
    private var countsBody

    /// A row's inset from the lane's edges, and the gap under it.
    private static let rowInset = ThemeSpace.related
    private static let rowGap = ThemeSpace.hairline
    /// Every row's height, declared rather than measured because the lazy stack
    /// only estimates unbuilt rows and `QueueDragCoordinator` divides by it.
    static let rowHeight = MacTrackRow.listedHeight + rowGap

    /// `nil` hides the header label, for when only one list is visible.
    let title: String?
    let shuffled: Bool
    let count: Int
    let itemAt: (Int) -> BridgeQueueEntry?
    /// Names the list the lane reads, which restarts the rows' holds when the
    /// store replaces the list. The manual lane passes `nil` because it reads
    /// all its rows at once.
    let loadEpoch: LoadEpoch?
    /// Hold the row at an index in the lane's list for as long as the call
    /// runs, so the list reads around it. `nil` for the manual lane.
    let holdRow: (@MainActor (_ index: Int) async -> Void)?
    let acceptsExternalDrops: Bool
    /// This lane's key in the drag coordinator.
    let laneId: BridgeQueueLane
    /// The row under the pointer in either lane, by entry id rather than slot.
    let rowHover: QueueRowHover
    /// The shared drag state every row shift is derived from.
    let coordinator: QueueDragCoordinator
    /// Empties this lane; offered only while the lane has rows.
    let onClear: () -> Void
    let onSkipTo: (String) -> Void
    let onRemove: (String) -> Void
    /// Move `entryId` to `position` among `lane`'s rows, answering whether it
    /// moved: `false` when the queue changed first and nothing moved.
    let onReorder:
        @MainActor (
            _ entryId: String, _ lane: BridgeQueueLane, _ position: UInt64
        ) async throws -> Bool
    /// Shows why a reorder failed.
    let onReorderFailed: @MainActor (any Error) -> Void
    let onInsertTracks: ([String], Int) -> Void
    /// Shows that a drop's items failed to load.
    let onDropFailed: @MainActor (DisplayError) -> Void
    /// Sets this lane's shuffle; `nil` on the manual lane, which has none.
    let onSetShuffle: ((Bool) -> Void)?

    @Environment(BugReports.self)
    private var bugReports
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(\.listedTrackActions)
    private var listedTrackActions

    @State
    private var dropInsertIndex: Int?
    /// Rows collapsed before core confirms the removal, so the click responds
    /// at once. An entry id never names a later row, so an id left here after
    /// its entry left the lane matches nothing.
    @State
    private var removingEntryIds: Set<String> = []

    /// Display slots 0..<count resolved to source index and identity, mapped
    /// lazily so `itemAt` runs only for the rows the lazy stack builds.
    private var rowSlots: LazyMapCollection<Range<Int>, QueueRowSlot> {
        // Derived from the current count so a queue change mid-drag can't
        // leave a stale permutation.
        let move = coordinator.displayMove(for: laneId, count: count)
        return (0..<count).lazy
            .map { displaySlot in
                let sourceIndex = move?.source(at: displaySlot) ?? displaySlot
                let id = itemAt(sourceIndex)?.id ?? "unloaded-\(displaySlot)"
                return QueueRowSlot(
                    id: id,
                    displaySlot: displaySlot,
                    sourceIndex: sourceIndex
                )
            }
    }

    var body: some View {
        VStack(spacing: 0) {
            sectionHeader

            // Lazy because the context lane can span the whole library; rows
            // set their own gap.
            LazyVStack(spacing: 0) {
                ForEach(rowSlots) { slot in
                    let item = itemAt(slot.sourceIndex)
                    let isFloating =
                        item != nil
                        && coordinator.floatingEntryId(in: laneId) == item?.id
                    let isRemoving =
                        item.map { removingEntryIds.contains($0.id) } ?? false
                    queueRow(item, index: slot.displaySlot)
                        .padding(.horizontal, Self.rowInset)
                        .padding(.bottom, Self.rowGap)
                        // Loaded or placeholder, every row takes the pitch the
                        // coordinator's slot math assumes.
                        .frame(height: Self.rowHeight)
                        // Removal clips the row from the bottom; the collapse
                        // rides the remove action's spring, the fade its own
                        // curve.
                        .frame(height: isRemoving ? 0 : nil, alignment: .top)
                        .clipped()
                        .opacity(isRemoving ? 0 : 1)
                        .countedAnimation(
                            .linear(duration: 0.25),
                            value: isRemoving
                        )
                        // The drop line sits over the gap, on the bottom of
                        // the row above it; gap 0 uses row 0's top.
                        .overlay(alignment: .bottom) {
                            if insertGapForLine == slot.displaySlot + 1 {
                                MacQueueInsertLine()
                            }
                        }
                        .overlay(alignment: .top) {
                            if slot.displaySlot == 0, insertGapForLine == 0 {
                                MacQueueInsertLine()
                            }
                        }
                        // The dragged row keeps its slot and gesture but is
                        // hidden while the floating copy draws it.
                        .opacity(isFloating ? 0 : 1)
                        .readRowTask(
                            id: QueueRowLoadID(
                                epoch: loadEpoch,
                                index: slot.sourceIndex
                            )
                        ) {
                            await holdRow?(slot.sourceIndex)
                        }
                        .onDrop(
                            of: [UTType.plainText],
                            delegate: QueueDropDelegate(
                                targetIndex: slot.displaySlot,
                                acceptsExternalDrops: acceptsExternalDrops,
                                dropInsertIndex: $dropInsertIndex,
                                onInsertTracks: onInsertTracks,
                                onDropFailed: onDropFailed,
                                bugReporter: bugReports
                            )
                        )
                }
            }
            .overlay(alignment: .top) { floatingRowLayer }
            // The coordinator maps cursor positions onto slots with this frame.
            .onGeometryChange(for: CGRect.self) { proxy in
                proxy.frame(in: .named("queuePane"))
            } action: { frame in
                coordinator.setRowsGeometry(
                    laneId,
                    frame: frame,
                    rowCount: count
                )
            }
            // Only an empty lane needs this line; otherwise the last row's
            // bottom overlay marks the append gap.
            if acceptsExternalDrops, count == 0 {
                MacQueueInsertLine()
                    .opacity(insertGapForLine == 0 ? 1 : 0)
            }

            // The manual lane's append drop zone and cross-lane append target;
            // a thin spacer on the context lane. The manual lane's zone lies
            // over the gap above the next lane's heading and takes no room of
            // its own, as the board draws the lanes.
            if acceptsExternalDrops {
                Color.clear
                    .frame(height: 0)
                    .overlay(alignment: .top) { appendZone }
            }
            else {
                appendZone
            }
        }
        // Drop the hover when a drag starts, since `.onHover` won't fire again
        // until it ends.
        .onChange(of: coordinator.isDragging) {
            if coordinator.isDragging {
                rowHover.clear()
            }
        }
        .countsLayout(countsBody)
    }
}

/// `QueueSection`'s drag resolution, header, and row builders.
extension QueueSection {
    private var appendZoneHeight: CGFloat {
        acceptsExternalDrops ? ThemeSpace.edge : ThemeSpace.related
    }

    private var appendZone: some View {
        Color.clear
            .frame(height: appendZoneHeight)
            .onGeometryChange(for: CGRect.self) { proxy in
                proxy.frame(in: .named("queuePane"))
            } action: { frame in
                coordinator.setAppendFrame(laneId, frame: frame)
            }
            .onDrop(
                of: [UTType.plainText],
                delegate: QueueDropDelegate(
                    targetIndex: count,
                    acceptsExternalDrops: acceptsExternalDrops,
                    dropInsertIndex: $dropInsertIndex,
                    onInsertTracks: onInsertTracks,
                    onDropFailed: onDropFailed,
                    bugReporter: bugReports
                )
            )
    }

    /// The gap the lane draws its drop line over, `nil` hiding it: the manual
    /// lane's from an external drop or a cross-lane drag, either lane's from a
    /// row of its own held over a gap.
    private var insertGapForLine: Int? {
        if acceptsExternalDrops,
            let gap = dropInsertIndex
                ?? coordinator.manualInsertGap(manualCount: count)
        {
            return gap
        }
        return coordinator.dropGap(in: laneId, count: count)
    }

    /// Resolves a finished drag: a reorder commits, a context row dropped on
    /// the manual lane enqueues its track, and anything else settles back.
    private func handleDragEnd() {
        // A cross-lane drop skips the animation so the eye stays on the
        // enqueued row, not the source row flying home.
        guard !coordinator.isCrossLaneTargeting else {
            finishDrag()
            coordinator.settled()
            return
        }
        // The rows move aside under this spring; the floating copy glides
        // into its slot in AppKit under the same one, and tells the
        // coordinator once it has settled.
        withCountedAnimation(.snappy(duration: 0.2, extraBounce: 0)) {
            finishDrag()
        }
    }

    private func finishDrag() {
        let outcome = coordinator.finish(count: count)
        switch outcome {
        case .none:
            break
        case .insertIntoManual(let trackId, let gap):
            onInsertTracks([trackId], gap)
        case .reorder(let entryId, let move, let lane):
            commitReorder(entryId, move, lane)
        }
    }

    /// Hold `move` on screen and ask core to move the entry to the slot the
    /// move puts it in, where core finds the row it then sits before: the hold
    /// ends when the write returns, and the lane then draws its rows, and
    /// `onReorderFailed` shows the error when the write fails.
    private func commitReorder(
        _ entryId: String,
        _ move: QueueRowMove,
        _ lane: BridgeQueueLane
    ) {
        let commit = coordinator.hold(move, lane: lane)
        let coordinator = coordinator
        let onReorder = onReorder
        let onReorderFailed = onReorderFailed
        Task { @MainActor in
            do {
                let moved = try await onReorder(
                    entryId,
                    lane,
                    UInt64(move.to)
                )
                coordinator.reorderReturned(lane, commit: commit, moved: moved)
            }
            catch {
                coordinator.reorderReturned(lane, commit: commit, moved: false)
                onReorderFailed(error)
            }
        }
    }

    private var sectionHeader: some View {
        MacQueueSection(
            title: title,
            kind: .lane(
                MacQueueSection.Lane(
                    clear: count > 0
                        ? MacQueueSection.Clear(
                            label: clearLaneLabel,
                            action: onClear
                        ) : nil,
                    shuffle: onSetShuffle.map {
                        MacShuffleButton.Shuffle(on: shuffled, set: $0)
                    }
                )
            )
        )
        // In line with the rows' content, so Clear and shuffle sit over the
        // remove buttons.
        .padding(.horizontal, Self.rowInset)
    }

    /// What this lane's Clear empties, named for the tooltip and VoiceOver.
    private var clearLaneLabel: String {
        switch laneId {
        case .manual:
            return String(localized: "Clear up next")
        case .context:
            return String(localized: "Clear playing from")
        }
    }

    /// The dragged row drawn at the cursor, then gliding into its slot, in an
    /// AppKit layer that the cursor moves without SwiftUI. A copy, because
    /// `zIndex` has no effect in a lazy stack and a row raised in place would
    /// draw under the rows below it.
    private var floatingRowLayer: some View {
        let floating = coordinator.floatingRow(in: laneId)
        let isDragging = coordinator.isDragging
        return FloatingRowLayer(
            row: floating.map { floating in
                FloatingRowLayer.Row(
                    id: floating.item.id,
                    // The row as a value, not an index lookup: after core
                    // echoes the reorder, the old index belongs to another
                    // row.
                    content: AnyView(
                        MacQueueRowCopy(item: floating.item)
                            .environment(playbackStore)
                            .environment(
                                \.listedTrackActions,
                                listedTrackActions
                            )
                            .padding(.horizontal, Self.rowInset)
                            .padding(.bottom, Self.rowGap)
                            .frame(height: Self.rowHeight)
                            .shadow(
                                color: isDragging ? Theme.shadow : Color.clear,
                                radius: 6,
                                y: 2
                            )
                    ),
                    height: Self.rowHeight,
                    top: floating.top,
                    settlingTop: isDragging ? nil : floating.top
                )
            },
            pointer: coordinator.pointer(for: laneId),
            onSettled: { coordinator.settled() }
        )
        .allowsHitTesting(false)
    }

    /// The list the lane's tracks are picked in.
    private var picksIn: BridgeTrackList {
        switch laneId {
        case .manual: .upNext
        case .context: .upcoming
        }
    }

    /// A row at `index`: the resolved item, or a placeholder while it loads.
    private func queueRow(_ item: BridgeQueueEntry?, index: Int) -> some View {
        Group {
            if let item {
                MacQueueRow(
                    item: item,
                    // No hover during a drag: rows sliding under the pointer
                    // fire hover events.
                    isHovered: {
                        rowHover.entryId == item.id && !coordinator.isDragging
                    },
                    onHoverChanged: { hovering in
                        rowHover.set(hovering, entryId: item.id)
                    },
                    onSkipTo: onSkipTo,
                    onRemove: { id in
                        // Collapse first and send the remove once the collapse
                        // has finished, so core's echo can't cut it short.
                        withCountedAnimation(.spring(duration: 0.2)) {
                            _ = removingEntryIds.insert(id)
                        } completion: {
                            onRemove(id)
                        }
                    },
                    list: picksIn
                )
                // An in-process reorder drag rather than an AppKit drag
                // session, so `onEnded` reliably ends it; `minimumDistance`
                // keeps clicks working.
                .gesture(
                    DragGesture(
                        minimumDistance: 4,
                        coordinateSpace: .named("queuePane")
                    )
                    .onChanged { value in
                        if coordinator.isDragging {
                            withCountedAnimation(
                                .snappy(duration: 0.15, extraBounce: 0)
                            ) {
                                coordinator.update(location: value.location)
                            }
                        }
                        else {
                            // A drag begins only in canonical order, so the
                            // display slot is the canonical slot.
                            coordinator.begin(
                                lane: laneId,
                                item: item,
                                startSlot: index,
                                location: value.location
                            )
                        }
                    }
                    .onEnded { _ in
                        handleDragEnd()
                    }
                )
            }
            else {
                MacQueuePlaceholderRow()
            }
        }
    }
}
