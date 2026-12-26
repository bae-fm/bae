import BaeKit

extension BridgePersonSection {
    /// How many positions a person's page lays out of the section, whose rows
    /// are `list`'s: for Works, the `shown` that comes with the rows, and for
    /// another section the list's positions, at most `most`. Until the rows of
    /// Works arrive, or the count of another section answers, it is the
    /// section's `shown`.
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
        guard list.isCounted else { return Int(shown) }
        return min(list.stackPositionCount, Int(most))
    }
}
