extension CollectionDifference {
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
