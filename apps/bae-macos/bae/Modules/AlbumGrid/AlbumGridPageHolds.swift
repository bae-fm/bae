import BaeKit
import BaeKitServices

/// The pages the grid's list keeps loaded for the grid: each list position
/// of a card or placeholder the grid builds holds its page, from a task that
/// ends when the position leaves what the grid builds, or when another list
/// replaces the list.
@MainActor
final class AlbumGridPageHolds {
    private var epoch: LoadEpoch?
    private var holds: [Int: Task<Void, Never>] = [:]

    /// Holds the pages of `positions` of `list`, and lets every other go.
    func hold(_ positions: Set<Int>, of list: AlbumList) {
        if epoch != list.loadEpoch {
            releaseAll()
            epoch = list.loadEpoch
        }
        for (position, hold) in holds where !positions.contains(position) {
            hold.cancel()
            holds[position] = nil
        }
        // The list reports the rows on screen as each hold starts. Started
        // in position order, each report begins at the first of them.
        for position in positions.sorted() where holds[position] == nil {
            holds[position] = Task { await list.holdPage(containing: position) }
        }
    }

    /// Lets every page go.
    func releaseAll() {
        for hold in holds.values {
            hold.cancel()
        }
        holds.removeAll()
        epoch = nil
    }
}
