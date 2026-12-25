/// Actions the person can take on the card of a pause between sides.
enum SidePauseInteraction: Hashable, Sendable {
    /// Return plays the next side.
    case pressReturn
    /// Escape closes the card.
    case pressEscape
    /// Play plays the next side.
    case play
    /// Close closes the card.
    case close
    /// A click on the card itself does nothing.
    case clickCard
    /// A click clears the box that keeps pausing.
    case clearKeepPausing
    /// A click on the scrim closes the card.
    case clickScrim
    /// The countdown's line counts down as time passes.
    case countDown
}
