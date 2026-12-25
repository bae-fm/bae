import BaeKit
import BaeKitServices

/// The pages the grid's list keeps loaded for the grid: each list position
/// of a card or placeholder the grid builds holds its page, until the
/// position leaves what the grid builds, or another list replaces the list.
@MainActor
final class AlbumGridPageHolds {
    private var epoch: LoadEpoch?
    private let holds = TaskHolds<Int>()

    /// Holds the pages of `positions` of `list`, and lets every other go.
    func hold(_ positions: Set<Int>, of list: AlbumList) {
        if epoch != list.loadEpoch {
            releaseAll()
            epoch = list.loadEpoch
        }
        holds.hold(positions) { position in
            Task { await list.holdPage(containing: position) }
        }
    }

    /// Lets every page go.
    func releaseAll() {
        holds.releaseAll()
        epoch = nil
    }
}
