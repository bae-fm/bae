import Foundation

/// What a pane drew before the selection moved. The pane keeps drawing it
/// until every read of the newly selected value has returned, and then drops
/// it.
struct SetAsideValue<Value> {
    private(set) var value: Value?

    /// Keep `value`, the one the pane drew until now, while the selection
    /// moves to another.
    mutating func keep(_ value: Value?) {
        self.value = value
    }

    /// Drop the kept value: the pane draws the new one, or none.
    mutating func release() {
        value = nil
    }

    /// What the pane draws for the selected value: its `own`, or, until it has
    /// one, the kept value.
    func shown(own: Value?) -> Value? {
        own ?? value
    }
}
