import XCTest

extension XCUIElement {
    /// Lift the row with a long press and drop it on `target`, at `edge` of
    /// the target's height from its top, which is between 0 and 1: the list
    /// moves the row to the place of the row under the finger, and past the
    /// last row there is none. The list lifts the row only after the press,
    /// and the system's drag session reports where the finger is only once
    /// it has started, which on a slow simulator comes after the finger has
    /// stopped. So the drag is slow and ends with a hold that outlasts that
    /// start.
    @MainActor
    func dragRow(onto target: XCUIElement, atEdge edge: CGFloat) {
        coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(
                forDuration: 1.0,
                thenDragTo: target.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: edge)),
                withVelocity: .slow,
                thenHoldForDuration: 1.5
            )
    }
}
