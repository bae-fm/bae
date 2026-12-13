import MacComponents
import Testing

@MainActor
@Suite("Side pane motion")
struct SidePaneMotionTests {
    @Test("the pane moves until every spring of it has ended")
    func movesUntilEverySpringEnds() {
        let motion = SidePaneMotion()
        #expect(!motion.isMoving)
        motion.toggled()
        // A second toggle while the first spring runs adds one beside it.
        motion.toggled()
        motion.springEnded()
        #expect(motion.isMoving)
        motion.springEnded()
        #expect(!motion.isMoving)
    }
}
