import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

// periphery:ignore
/// A row's hold task identity: the list the lane reads, so a new list
/// restarts the hold, and the absolute index.
private struct QueueRowLoadID: Hashable {
    let epoch: LoadEpoch?
    let index: Int
}

/// One queue lane's rows as the table asks for them: its title, what it
/// offers and how to read its entries. `itemAt` returns `nil` for a row not
/// yet read, which shows a placeholder; each row the table shows asks the
/// context lane's list, through `holdRow`, to read the window around its
/// index.
struct QueueLane {
    let id: BridgeQueueLane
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
    /// Empties this lane; offered only while the lane has rows.
    let onClear: () -> Void
    /// Sets this lane's shuffle; `nil` on the manual lane, which has none.
    let onSetShuffle: ((Bool) -> Void)?

    /// Whether the lane draws a heading: it has a label, or Clear or shuffle.
    var hasHeader: Bool {
        title != nil || count > 0 || onSetShuffle != nil
    }

    /// The list the lane's tracks are picked in.
    var picksIn: BridgeTrackList {
        switch id {
        case .manual: .upNext
        case .context: .upcoming
        }
    }
}

/// A queue lane's heading: its title as an eyebrow, then Clear and the
/// shuffle toggle.
struct QueueLaneHeader: View {
    @CountsBody(QueueLaneHeader.self)
    private var countsBody

    let lane: QueueLane

    var body: some View {
        MacQueueSection(
            title: lane.title,
            kind: .lane(
                MacQueueSection.Lane(
                    clear: lane.count > 0
                        ? MacQueueSection.Clear(
                            label: clearLabel,
                            action: lane.onClear
                        ) : nil,
                    shuffle: lane.onSetShuffle.map {
                        MacShuffleButton.Shuffle(on: lane.shuffled, set: $0)
                    }
                )
            )
        )
        // In line with the rows' content, so Clear and shuffle sit over the
        // remove buttons.
        .padding(.horizontal, QueueRowMetrics.inset)
        .countsLayout(countsBody)
    }

    /// What this lane's Clear empties, named for the tooltip and VoiceOver.
    private var clearLabel: String {
        switch lane.id {
        case .manual:
            return String(localized: "Clear up next")
        case .context:
            return String(localized: "Clear playing from")
        }
    }
}

/// A row of a lane: its entry, or a placeholder while the list reads it.
struct QueueEntryRowView: View {
    @CountsBody(QueueEntryRowView.self)
    private var countsBody

    let item: BridgeQueueEntry?
    let source: Int
    let picksIn: BridgeTrackList
    let loadEpoch: LoadEpoch?
    let holdRow: (@MainActor (Int) async -> Void)?
    let rowHover: QueueRowHover
    let onSkipTo: (String) -> Void
    let onRemove: (String) -> Void

    var body: some View {
        Group {
            if let item {
                MacQueueRow(
                    item: item,
                    isHovered: { rowHover.entryId == item.id },
                    onHoverChanged: { hovering in
                        rowHover.set(hovering, entryId: item.id)
                    },
                    onSkipTo: onSkipTo,
                    onRemove: onRemove,
                    list: picksIn
                )
            }
            else {
                MacQueuePlaceholderRow()
            }
        }
        .padding(.horizontal, QueueRowMetrics.inset)
        .padding(.bottom, QueueRowMetrics.gap)
        // Loaded or placeholder, every row takes the pitch the table assumes.
        .frame(height: QueueRowMetrics.height)
        .readRowTask(id: QueueRowLoadID(epoch: loadEpoch, index: source)) {
            await holdRow?(source)
        }
        .countsLayout(countsBody)
    }
}
