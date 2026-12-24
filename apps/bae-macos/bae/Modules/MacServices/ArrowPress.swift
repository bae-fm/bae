/// A press of the Up or Down arrow key on a list.
public struct ArrowPress: Equatable, Sendable {
    public let down: Bool
    /// Whether Shift extends the selection to the release the press picks.
    public let extend: Bool

    public init(down: Bool, extend: Bool) {
        self.down = down
        self.extend = extend
    }
}
