import BaeKit

extension BridgePersonSection {
    /// How many positions a person's page lays out of the section, whose rows
    /// are `list`'s: for Works, the `shown` that comes with the rows, and for
    /// another section the list's positions, at most `most`. Until the rows of
    /// Works arrive, or the rows and the count of another section do, it is the
    /// section's `shown`. This reads no count of the list before its rows, so
    /// a count that answers first runs no view that called this.
    @MainActor
    public func positionsLaidOut<Row>(of list: PaginatedList<Row>) -> Int {
        if kind == .works {
            guard let delivered = list.delivered else { return Int(shown) }
            guard let pageShown = delivered.shown else {
                preconditionFailure(
                    "A delivery of a person's works says how many rows the page shows"
                )
            }
            return pageShown
        }
        guard list.delivered != nil, list.isCounted else { return Int(shown) }
        return min(list.stackPositionCount, Int(most))
    }
}
