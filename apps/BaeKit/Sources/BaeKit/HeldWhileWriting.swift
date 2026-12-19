/// A value a view draws while writes of it run: the newest value the person
/// chose and the number of writes that still run. The view draws the value
/// until the last write returns, and then draws what the library stores.
///
/// The count is in a reference the view's state shares, so a write that
/// starts or ends with the value unchanged assigns no state and runs no
/// body: the view reads the count but does not draw it.
public struct HeldWhileWriting<Value: Equatable> {
    public private(set) var value: Value
    private let count: Count

    /// The number of writes that still run.
    public var writes: Int { count.writes }

    private final class Count {
        var writes = 0
    }

    private init(value: Value, count: Count) {
        self.value = value
        self.count = count
    }

    /// Draws `value` from now on, before its write starts. The count of
    /// running writes stays as it is.
    public static func show(_ held: inout Self?, _ value: Value) {
        guard held?.value != value else { return }
        held = Self(value: value, count: held?.count ?? Count())
    }

    /// Counts one more running write, and draws its `value`. Call it inside
    /// the work that a retry runs again, so each run counts itself.
    public static func start(_ held: inout Self?, holding value: Value) {
        let count = held?.count ?? Count()
        count.writes += 1
        guard held?.value != value else { return }
        held = Self(value: value, count: count)
    }

    /// Counts one write as returned. An earlier write's return leaves a later
    /// write's value held; the last write's return releases it.
    public static func end(_ held: inout Self?) {
        if let count = held?.count, count.writes > 1 {
            count.writes -= 1
        }
        else {
            held = nil
        }
    }
}
