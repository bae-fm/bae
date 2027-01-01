extension BridgeSyncShown {
    /// The computer that keeps the library, while it does not answer.
    public var computerAway: String? {
        guard case .computerNotReached(let computer, _, _) = cause else {
            return nil
        }
        return computer
    }
}
