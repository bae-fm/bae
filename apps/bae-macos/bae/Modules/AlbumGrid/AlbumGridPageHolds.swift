import BaeKit
import BaeKitServices

/// The pages the grid's list keeps loaded for the grid: each list position
/// of a card or placeholder the grid builds holds its page, until the
/// position leaves what the grid builds, or another list replaces the list.
/// The list hears of each change of the built positions as one change.
@MainActor
final class AlbumGridPageHolds {
    private var held: (list: AlbumList, positions: Set<Int>)?

    /// Holds the pages of `positions` of `list`, and lets every other go.
    func hold(_ positions: Set<Int>, of list: AlbumList) {
        if let held, held.list !== list { releaseAll() }
        let before = held?.positions ?? []
        guard positions != before else { return }
        held = (list, positions)
        list.changeHolds(
            taking: positions.subtracting(before),
            releasing: before.subtracting(positions)
        )
    }

    /// Lets every page go.
    func releaseAll() {
        guard let held else { return }
        self.held = nil
        held.list.changeHolds(taking: [], releasing: held.positions)
    }
}
