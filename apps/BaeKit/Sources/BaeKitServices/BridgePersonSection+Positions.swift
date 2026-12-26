import BaeKit

extension BridgePersonSection {
    /// How many positions a person's page lays out of the section, whose rows
    /// are `list`'s. The number comes from the same answer as those rows: the
    /// delivery's `shown` for Works, and else the list's positions, at most
    /// `most`. Until the list has delivered rows, it is the section's `shown`,
    /// and this reads no count of the list, so a count that answers first runs
    /// no view that called this.
    @MainActor
    public func positionsLaidOut<Row>(of list: PaginatedList<Row>) -> Int {
        guard let delivered = list.delivered else { return Int(shown) }
        if kind == .works { return delivered.shown ?? Int(shown) }
        return min(list.stackPositionCount, Int(most))
    }
}
