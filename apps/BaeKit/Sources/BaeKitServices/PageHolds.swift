/// The pages a view that draws its own rows keeps loaded: each list position
/// the view shows holds its page from a task that ends when the position
/// leaves the view.
@MainActor
public final class PageHolds {
    private var holds: [Int: Task<Void, Never>] = [:]

    public init() {}

    /// Holds `positions` and lets every other go. `start` starts the task
    /// that holds a position which had none.
    public func hold(
        _ positions: Set<Int>,
        start: (Int) -> Task<Void, Never>
    ) {
        for (position, hold) in holds where !positions.contains(position) {
            hold.cancel()
            holds[position] = nil
        }
        // The list reports the rows on screen as each hold starts. Started
        // in position order, each report begins at the first of them.
        for position in positions.sorted() where holds[position] == nil {
            holds[position] = start(position)
        }
    }

    /// Lets every page go.
    public func releaseAll() {
        for hold in holds.values {
            hold.cancel()
        }
        holds.removeAll()
    }
}
