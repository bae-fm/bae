import XCTest

extension XCUIElement {
    /// Lift the row with a long press and drop it on `target`, at `edge` of
    /// the target's height from its top. The list lifts the row only after
    /// the press, and drops it where the drag ends only once it has followed
    /// the drag, so the drag is slow and ends with a hold.
    @MainActor
    func dragRow(onto target: XCUIElement, atEdge edge: CGFloat) {
        coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(
                forDuration: 1.0,
                thenDragTo: target.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: edge)),
                withVelocity: .slow,
                thenHoldForDuration: 0.5
            )
    }
}
