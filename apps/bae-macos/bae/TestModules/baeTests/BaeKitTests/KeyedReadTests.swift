import Observation
import Testing

@testable import BaeKitServices

@MainActor
struct KeyedReadTests {
    @Test("a hide that changes nothing tells no observer")
    func hideThatChangesNothingTellsNoObserver() async {
        let read = KeyedRead<String, Int>()

        await confirmation("the observer was told", expectedCount: 0) { told in
            withObservationTracking {
                _ = read.shown
                _ = read.failure
            } onChange: {
                told()
            }
            read.hide()
        }
    }
}
