extension CollectionDifference {
    /// Whether the table makes the change with no animation, keeping the row
    /// at `kept.old`, which the change puts at `kept.new`, where it is on
    /// screen. A row whose index stays has as many rows above it as before, so
    /// the table has nothing to scroll and plays the change. A change of rows
    /// all above that row is the exception: it is off screen, and playing it
    /// shifts the rows on screen.
    func appliesAtOnce(keeping kept: (old: Int, new: Int)) -> Bool {
        kept.old != kept.new
            || allSatisfy { change in
                switch change {
                case .remove(let at, _, _), .insert(let at, _, _):
                    at < kept.old
                }
            }
    }

    /// Where the element at `offset` of the collection the difference starts
    /// from is once changed; nil when the difference removes it.
    func offset(after offset: Int) -> Int? {
        var moved = offset
        for case .remove(let at, _, _) in removals {
            if at == offset { return nil }
            if at < offset { moved -= 1 }
        }
        // The insertions come from the first element to the last.
        for case .insert(let at, _, _) in insertions where at <= moved {
            moved += 1
        }
        return moved
    }

    /// The nearest element at or above `first` that `keeps` takes and the
    /// difference leaves in the collection, at its offset before and after.
    func stayingRow(
        from first: Int,
        keeps: (Int) -> Bool
    ) -> (old: Int, new: Int)? {
        for old in stride(from: first, through: 0, by: -1) where keeps(old) {
            if let new = offset(after: old) { return (old, new) }
        }
        return nil
    }
}
