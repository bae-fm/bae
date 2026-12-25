import BaeKitStore

/// The tasks a view runs for what it shows: one for each key, from the time
/// the key arrives until it leaves. A view that draws its own rows keeps each
/// position's page loaded so, and the import list decodes each row's cover so.
@MainActor
public final class TaskHolds<Key: Hashable> {
    private var holds: [Key: Task<Void, Never>] = [:]

    public init() {}

    /// Holds `keys` and lets every other go. `start` starts, in the order of
    /// `keys`, the task of each key which had none.
    public func hold(
        _ keys: [Key],
        start: (Key) -> Task<Void, Never>
    ) {
        let wanted = Set(keys)
        for (key, hold) in holds where !wanted.contains(key) {
            hold.cancel()
            holds[key] = nil
        }
        for key in keys where holds[key] == nil {
            // The task runs until its key leaves, so it is no part of a
            // command that brought the key in.
            holds[key] = UnansweredCommand.apart { start(key) }
        }
    }

    /// Lets every key go.
    public func releaseAll() {
        for hold in holds.values {
            hold.cancel()
        }
        holds.removeAll()
    }
}

extension TaskHolds where Key == Int {
    /// Holds `positions` of a list and lets every other go. `start` starts
    /// the task that holds a position which had none.
    public func hold(
        _ positions: Set<Int>,
        start: (Int) -> Task<Void, Never>
    ) {
        // The list reports the rows on screen as each hold starts. Started
        // in position order, each report begins at the first of them.
        hold(positions.sorted(), start: start)
    }
}
