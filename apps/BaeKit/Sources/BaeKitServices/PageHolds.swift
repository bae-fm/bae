/// The pages a list keeps loaded for a screen that builds its rows together:
/// each list position of a row the screen builds holds its page, until the
/// position leaves what the screen builds, or another list replaces the list.
/// The list hears of each change of the built positions as one change, so
/// that no report of the rows on screen names only some of them.
@MainActor
public final class PageHolds<Row: Identifiable & Sendable & Equatable>
where Row.ID: Sendable {
    private var held: (list: PaginatedList<Row>, positions: Set<Int>)?

    public init() {}

    /// Holds the pages of `positions` of `list`, and lets every other go.
    public func hold(_ positions: Set<Int>, of list: PaginatedList<Row>) {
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
    public func releaseAll() {
        guard let held else { return }
        self.held = nil
        held.list.changeHolds(taking: [], releasing: held.positions)
    }
}
