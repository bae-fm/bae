import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// One queue lane's rows as the table asks for them: its title, what it
/// offers and how to read its entries. `itemAt` returns `nil` for a row not
/// yet read, which shows a placeholder.
struct QueueLane {
    let id: BridgeQueueLane
    /// `nil` hides the header label, for when only one list is visible.
    let title: String?
    let shuffled: Bool
    let count: Int
    let itemAt: (Int) -> BridgeQueueEntry?
    /// The list the lane reads a part of; `nil` for the manual lane, which
    /// reads all its rows at once.
    let list: QueueLaneList?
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

/// The list that a lane reads a part of.
struct QueueLaneList {
    /// Names the list, which restarts the table's holds when the store
    /// replaces it; `nil` while none is open.
    let epoch: LoadEpoch?
    /// Hold the row at an index in the list for as long as the call runs, so
    /// the list reads around it. The table asks for each row in view.
    let holdRow: @MainActor (_ index: Int) async -> Void
    /// The list's `topRowMovedBy`.
    let topRowMovedBy: @MainActor () -> Int
    /// The play that filled the rows the list has read.
    let play: @MainActor () -> Int64?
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
    let picksIn: BridgeTrackList
    let isHovered: () -> Bool
    let onSkipTo: (String) -> Void
    let onRemove: (String) -> Void

    var body: some View {
        Group {
            if let item {
                MacQueueRow(
                    item: item,
                    isHovered: isHovered,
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
        .countsLayout(countsBody)
    }
}
