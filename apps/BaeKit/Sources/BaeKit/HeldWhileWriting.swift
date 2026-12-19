/// A value a view draws while writes of it run: the newest value the person
/// chose and the number of writes that still run. The view draws the value
/// until the last write returns, and then draws what the library stores.
public struct HeldWhileWriting<Value> {
    public private(set) var value: Value
    public private(set) var writes: Int

    private init(value: Value, writes: Int) {
        self.value = value
        self.writes = writes
    }

    /// Draws `value` from now on, before its write starts. The count of
    /// running writes stays as it is.
    public static func show(_ held: inout Self?, _ value: Value) {
        held = Self(value: value, writes: held?.writes ?? 0)
    }

    /// Counts one more running write, and draws its `value`. Call it inside
    /// the work that a retry runs again, so each run counts itself.
    public static func start(_ held: inout Self?, holding value: Value) {
        held = Self(value: value, writes: (held?.writes ?? 0) + 1)
    }

    /// Counts one write as returned. An earlier write's return leaves a later
    /// write's value held; the last write's return releases it.
    public static func end(_ held: inout Self?) {
        if let writes = held?.writes, writes > 1 {
            held?.writes = writes - 1
        }
        else {
            held = nil
        }
    }
}
